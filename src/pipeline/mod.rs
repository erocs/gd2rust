//! Pipeline orchestrator — wires all stages in order, enforces invariants, and
//! collects diagnostics into a single result.
//!
//! See `docs/api/pipeline.md` for the full API specification.

use std::collections::HashSet;
use std::path::PathBuf;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::emitter::{EmitOutput, EmitterConfig};
use crate::shared::Diagnostic;
use crate::type_map::TypeMap;
use crate::api_map::ApiMap;

#[cfg(test)]
mod tests;

// ── PipelineConfig ────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct PipelineConfig {
    pub registry_config: RegistryConfig,
    pub transpile_files: Vec<PathBuf>,
    pub emitter_config: EmitterConfig,
}

impl PipelineConfig {
    pub fn transpile_all(registry_config: RegistryConfig, emitter_config: EmitterConfig) -> Self {
        let transpile_files = registry_config.source_files.clone();
        PipelineConfig {
            registry_config,
            transpile_files,
            emitter_config,
        }
    }
}

// ── PipelineResult ────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct PipelineResult {
    pub emit_output: EmitOutput,
    pub warnings: Vec<Diagnostic>,
}

// ── Pipeline ──────────────────────────────────────────────────────────────────

pub struct Pipeline {
    type_map: Box<dyn TypeMap>,
    api_map: Box<dyn ApiMap>,
    verbose: bool,
}

impl Pipeline {
    pub fn new(type_map: Box<dyn TypeMap>, api_map: Box<dyn ApiMap>) -> Self {
        Pipeline { type_map, api_map, verbose: false }
    }

    /// Enable verbose stage-by-stage logging to stderr.
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    pub fn run(&self, config: PipelineConfig) -> Result<PipelineResult, Vec<Diagnostic>> {
        let verbose = self.verbose;

        // Stage 1: Build registry — gate on registry errors.
        if verbose { eprintln!("[gd2rust] building class registry..."); }
        let registry = ClassRegistry::build(config.registry_config.clone())
            .map_err(|errs| errs.into_iter().map(|e| e.into_diagnostic()).collect::<Vec<_>>())?;
        if verbose { eprintln!("[gd2rust] registry built ({} classes)", registry.class_count()); }

        let godot_version = registry.godot_version().to_string();

        // Determine which files to transpile.
        let source_files = &config.registry_config.source_files;
        let transpile_set: HashSet<PathBuf> = if config.transpile_files.is_empty() {
            source_files.iter().cloned().collect()
        } else {
            // Only transpile files that are also in registry source_files (silently ignore others).
            let registry_set: HashSet<PathBuf> = source_files.iter().cloned().collect();
            config.transpile_files.iter()
                .filter(|p| registry_set.contains(*p))
                .cloned()
                .collect()
        };

        // Build the set of class names (and "ClassName::method_name" pairs) being transpiled.
        // Class names are used for crate_deps; method pairs let codegen distinguish
        // user-defined #[func] methods (which need bind_mut) from inherited Godot API methods.
        // Also build user_class_parents: class_name → extends for resolving native base classes.
        let mut transpile_class_names: HashSet<String> = HashSet::new();
        let mut user_class_parents: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        for path in source_files.iter().filter(|p| transpile_set.contains(*p)) {
            let Ok(src) = std::fs::read_to_string(path) else { continue; };
            let mut class_name: Option<String> = None;
            let mut extends_name: Option<String> = None;
            let indent_depth: usize = 0; // track only top-level funcs
            for line in src.lines() {
                let trimmed = line.trim();
                // Detect class_name declaration.
                if let Some(rest) = trimmed.strip_prefix("class_name") {
                    if let Some(name) = rest.trim().split_whitespace().next() {
                        class_name = Some(name.to_string());
                        transpile_class_names.insert(name.to_string());
                    }
                }
                // Detect extends declaration (top-level, unindented).
                if !line.starts_with(' ') && !line.starts_with('\t') {
                    if let Some(rest) = trimmed.strip_prefix("extends ").or_else(|| trimmed.strip_prefix("extends\t")) {
                        if let Some(parent) = rest.trim().split_whitespace().next() {
                            extends_name = Some(parent.to_string());
                        }
                    }
                }
                // Detect top-level func declarations (only unindented = class body methods).
                // GDScript top-level funcs start at column 0 with "func ".
                let _ = indent_depth;
                if !line.starts_with(' ') && !line.starts_with('\t') {
                    let func_prefix = trimmed.strip_prefix("func ")
                        .or_else(|| trimmed.strip_prefix("func\t"));
                    if let Some(rest) = func_prefix {
                        if let Some(raw_name) = rest.split('(').next().map(|s| s.trim()) {
                            // Strip leading underscores (GDScript virtual methods use _ready etc.)
                            let method_name = raw_name.trim_start_matches('_');
                            if !method_name.is_empty() {
                                if let Some(cn) = &class_name {
                                    transpile_class_names.insert(format!("{cn}::{raw_name}"));
                                    transpile_class_names.insert(format!("{cn}::{method_name}"));
                                }
                            }
                        }
                    }
                }
            }
            // Fallback: if no class_name found, use file stem.
            if class_name.is_none() {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    transpile_class_names.insert(stem.to_string());
                }
            }
            // Record user class parent if both class_name and extends were found.
            if let (Some(cn), Some(parent)) = (class_name, extends_name) {
                user_class_parents.insert(cn, parent);
            }
        }

        // Stage 2–4: For each file to transpile, lex → parse → infer → codegen.
        let mut generated_sources = Vec::new();
        let mut all_errors: Vec<Diagnostic> = Vec::new();
        let mut all_warnings: Vec<Diagnostic> = Vec::new();

        for path in source_files.iter().filter(|p| transpile_set.contains(*p)) {
            // Read source.
            let src = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    all_errors.push(Diagnostic::error(
                        format!("Failed to read '{}': {e}", path.display()),
                        crate::shared::Span::dummy(),
                    ));
                    continue;
                }
            };

            // Lex.
            if verbose { eprintln!("[gd2rust] lexing: {}", path.display()); }
            let (tokens, lex_errors) = crate::lexer::lex(&src, path.clone());
            if verbose { eprintln!("[gd2rust]   {} tokens, {} lex errors", tokens.len(), lex_errors.len()); }
            for e in lex_errors {
                all_errors.push(e.into_diagnostic());
            }

            // Parse.
            if verbose { eprintln!("[gd2rust] parsing: {}", path.display()); }
            let (ast_file, parse_errors) = crate::parser::parse(&tokens);
            if verbose { eprintln!("[gd2rust]   {} top-level items, {} parse errors", ast_file.items.len(), parse_errors.len()); }
            for e in parse_errors {
                all_errors.push(e.into_diagnostic());
            }

            // Load scene map if a matching .tscn file exists alongside the .gd file.
            let scene_map = load_scene_map_for(path, verbose);

            // Type-infer.
            if verbose { eprintln!("[gd2rust] type-inferring: {}", path.display()); }
            let infer_result = crate::type_inferrer::infer_with_scene_map(
                ast_file, &registry, scene_map.as_ref(),
            );
            if verbose { eprintln!("[gd2rust]   {} diagnostics", infer_result.diagnostics.len()); }
            for d in infer_result.diagnostics {
                if d.is_error() {
                    all_errors.push(d);
                } else {
                    all_warnings.push(d);
                }
            }

            // Codegen.
            if verbose { eprintln!("[gd2rust] codegen: {}", path.display()); }
            let (mut gen_src, codegen_errors) = crate::codegen::generate(
                &infer_result.file,
                &infer_result.type_env,
                self.type_map.as_ref(),
                self.api_map.as_ref(),
                &transpile_class_names,
                &user_class_parents,
            );

            for e in codegen_errors {
                let d = e.into_diagnostic();
                if d.is_error() {
                    all_errors.push(d);
                } else {
                    all_warnings.push(d);
                }
            }

            // Fill in class_name from file stem if codegen returned empty.
            // Also replace the __GdClass placeholder in the source with the PascalCase name.
            if gen_src.class_name.is_empty() {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    let pascal = stem_to_pascal_case(stem);
                    gen_src.source = gen_src.source.replace("__GdClass", &pascal);
                    gen_src.class_name = stem.to_string();
                }
            }

            generated_sources.push(gen_src);
        }

        // Gate: if any errors accumulated, abort without writing files.
        if !all_errors.is_empty() {
            return Err(all_errors);
        }

        // Stage 5: Emit.
        let mut emit_output = crate::emitter::emit(
            generated_sources,
            config.emitter_config,
            &godot_version,
        ).map_err(|errs| errs.into_iter().map(|e| e.into_diagnostic()).collect::<Vec<_>>())?;

        // Convert written_files from relative to absolute paths so callers can
        // use them directly (e.g., path.exists() / fs::read_to_string(path)).
        let base = emit_output.project_dir.clone();
        emit_output.written_files = emit_output.written_files
            .into_iter()
            .map(|p| if p.is_relative() { base.join(&p) } else { p })
            .collect();

        Ok(PipelineResult {
            emit_output,
            warnings: all_warnings,
        })
    }
}

// ── helpers ───────────────────────────────────────────────────────────────────

/// Convert a snake_case or lower_snake file stem to PascalCase.
/// E.g., `coin_pickup` → `CoinPickup`, `bullet` → `Bullet`, `my_class` → `MyClass`.
fn stem_to_pascal_case(stem: &str) -> String {
    stem.split('_')
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect()
}

/// Try to load a `SceneMap` for `gd_path` by looking for a `.tscn` file with
/// the same stem in the same directory.  Returns `None` if no scene file exists
/// or it can't be read.
fn load_scene_map_for(gd_path: &std::path::Path, verbose: bool) -> Option<crate::scene_map::SceneMap> {
    let tscn_path = gd_path.with_extension("tscn");
    match std::fs::read_to_string(&tscn_path) {
        Ok(content) => {
            if verbose {
                eprintln!("[gd2rust]   loading scene map: {}", tscn_path.display());
            }
            Some(crate::scene_map::SceneMap::from_tscn(&content))
        }
        Err(_) => None,
    }
}

// ── rust_gdext_pipeline() ─────────────────────────────────────────────────────

pub fn rust_gdext_pipeline() -> Pipeline {
    use crate::backends::rust_gdext::{RustGdextTypeMap, RustGdextApiMap};
    Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
}
