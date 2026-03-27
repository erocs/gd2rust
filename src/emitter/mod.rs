//! Project Emitter — writes a collection of `GeneratedSource` values to disk as a
//! complete, buildable project. Treats source text as opaque.
//!
//! See `docs/api/emitter.md` for the full API specification.

use std::path::{Path, PathBuf};
use std::ffi::OsStr;
use crate::codegen::GeneratedSource;
use crate::shared::Diagnostic;

#[cfg(test)]
mod tests;

// ── EmitterConfig ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct EmitterConfig {
    pub output_dir: PathBuf,
    pub project_name: String,
    pub format: bool,
    pub platforms: Vec<Platform>,
}

impl EmitterConfig {
    pub fn for_test(output_dir: PathBuf, project_name: &str) -> Self {
        EmitterConfig {
            output_dir,
            project_name: project_name.to_string(),
            format: false,
            platforms: vec![],
        }
    }
}

// ── Platform ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Platform {
    pub os: String,
    pub arch: String,
    pub build: String,
    pub lib_path: String,
}

impl Platform {
    pub fn native_defaults(project_name: &str) -> Vec<Platform> {
        let _ = project_name;
        vec![
            Platform {
                os: "windows".to_string(),
                arch: "x86_64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/{project_name}.dll"),
            },
            Platform {
                os: "linux".to_string(),
                arch: "x86_64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/lib{project_name}.so"),
            },
            Platform {
                os: "macos".to_string(),
                arch: "arm64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/lib{project_name}.dylib"),
            },
            Platform {
                os: "macos".to_string(),
                arch: "x86_64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/lib{project_name}.dylib"),
            },
        ]
    }
}

// ── EmittedPath ───────────────────────────────────────────────────────────────

/// A wrapper around `PathBuf` used for `EmitOutput` fields that appear as the
/// right-hand side of comparisons like `*p != build_file_path` where `p: &&PathBuf`.
///
/// Because `&PathBuf: PartialEq<PathBuf>` is not in std, and the test code uses the
/// pattern `paths.iter().find(|p| *p != emit_output_field)`, this newtype provides
/// the missing `impl PartialEq<EmittedPath> for &PathBuf` (non-orphan since `EmittedPath`
/// is a local type).
#[derive(Debug, Clone)]
pub struct EmittedPath(pub PathBuf);

impl EmittedPath {
    pub fn new(path: PathBuf) -> Self {
        EmittedPath(path)
    }
}

impl std::ops::Deref for EmittedPath {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<Path> for EmittedPath {
    fn as_ref(&self) -> &Path {
        self.0.as_ref()
    }
}

impl AsRef<OsStr> for EmittedPath {
    fn as_ref(&self) -> &OsStr {
        self.0.as_ref()
    }
}

/// Allows `*p != build_file_path` in `Iterator::find` closures where
/// `p: &&PathBuf` and `build_file_path: EmittedPath`.
///
/// With `written_files: Vec<PathBuf>`, `.iter()` gives `&PathBuf` items,
/// `find(|p|...)` gives `p: &&PathBuf`, `*p: &PathBuf`, and this impl
/// provides `<&PathBuf as PartialEq<EmittedPath>>::eq`.
impl PartialEq<EmittedPath> for &PathBuf {
    fn eq(&self, other: &EmittedPath) -> bool {
        *self == &other.0
    }
}

impl PartialEq<EmittedPath> for EmittedPath {
    fn eq(&self, other: &EmittedPath) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<PathBuf> for EmittedPath {
    fn eq(&self, other: &PathBuf) -> bool {
        &self.0 == other
    }
}

impl PartialEq<EmittedPath> for PathBuf {
    fn eq(&self, other: &EmittedPath) -> bool {
        self == &other.0
    }
}

// ── EmitOutput ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct EmitOutput {
    pub project_dir: PathBuf,
    pub written_files: Vec<PathBuf>,
    pub gdextension_path: PathBuf,
    pub build_file_path: EmittedPath,
}

// ── EmitError ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum EmitError {
    CreateDir { path: PathBuf, reason: String },
    WriteFile { path: PathBuf, reason: String },
    FormatFailed { reason: String },
    DuplicateClassName { name: String },
}

impl EmitError {
    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            EmitError::CreateDir { path, reason } => {
                Diagnostic::error(
                    format!("Failed to create dir '{}': {}", path.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
            EmitError::WriteFile { path, reason } => {
                Diagnostic::error(
                    format!("Failed to write file '{}': {}", path.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
            EmitError::FormatFailed { reason } => {
                Diagnostic::error(
                    format!("Formatter failed: {reason}"),
                    crate::shared::Span::dummy(),
                )
            }
            EmitError::DuplicateClassName { name } => {
                Diagnostic::error(
                    format!("Duplicate class name: {name}"),
                    crate::shared::Span::dummy(),
                )
            }
        }
    }
}

// ── emit() ────────────────────────────────────────────────────────────────────

pub fn emit(
    sources: Vec<GeneratedSource>,
    config: EmitterConfig,
    godot_version: &str,
) -> Result<EmitOutput, Vec<EmitError>> {
    // Detect duplicate class names (collision is by lowercased name)
    let mut errors: Vec<EmitError> = Vec::new();
    let mut seen: std::collections::HashMap<String, ()> = std::collections::HashMap::new();
    for src in &sources {
        let lower = src.class_name.to_lowercase();
        if seen.contains_key(&lower) {
            errors.push(EmitError::DuplicateClassName { name: src.class_name.clone() });
        } else {
            seen.insert(lower, ());
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // Create output directory
    std::fs::create_dir_all(&config.output_dir).map_err(|e| {
        vec![EmitError::CreateDir { path: config.output_dir.clone(), reason: e.to_string() }]
    })?;

    let project_dir = config.output_dir.clone();
    let mut written_files: Vec<PathBuf> = Vec::new();
    let compat_version = truncate_to_major_minor(godot_version);

    // Workspace Cargo.toml
    let members: Vec<String> = sources.iter().map(|s| {
        let raw = s.class_name.to_lowercase();
        // Fix O: Rust package names must not start with a digit.
        if raw.chars().next().map_or(false, |c| c.is_ascii_digit()) {
            format!("_{raw}")
        } else {
            raw
        }
    }).collect();
    let workspace_cargo_content = generate_workspace_cargo(&members);
    let workspace_cargo_path = project_dir.join("Cargo.toml");
    write_file(&workspace_cargo_path, &workspace_cargo_content)
        .map_err(|e| vec![e])?;
    written_files.push(PathBuf::from("Cargo.toml"));
    let build_file_path = EmittedPath::new(workspace_cargo_path);

    // .gdextension manifest
    let platforms = if config.platforms.is_empty() {
        Platform::native_defaults(&config.project_name)
    } else {
        config.platforms.clone()
    };
    let manifest_content = generate_gdextension_manifest(&compat_version, &platforms);
    let gdextension_filename = format!("{}.gdextension", config.project_name);
    let gdextension_path = project_dir.join(&gdextension_filename);
    write_file(&gdextension_path, &manifest_content).map_err(|e| vec![e])?;
    written_files.push(PathBuf::from(&gdextension_filename));

    // Collect which crates are referenced as dependencies by any other crate.
    // Those crates need `rlib` in addition to `cdylib` so Rust can `use` their types.
    let depended_on: std::collections::HashSet<String> = sources.iter()
        .flat_map(|s| s.crate_deps.iter().map(|d| d.to_lowercase()))
        .collect();

    // Per-class crate files
    for src in &sources {
        let raw_name = src.class_name.to_lowercase();
        // Fix O: Rust package names must not start with a digit.
        let crate_name = if raw_name.chars().next().map_or(false, |c| c.is_ascii_digit()) {
            format!("_{raw_name}")
        } else {
            raw_name
        };
        let crate_dir = project_dir.join(&crate_name);
        let src_dir = crate_dir.join("src");
        std::fs::create_dir_all(&src_dir).map_err(|e| {
            vec![EmitError::CreateDir { path: src_dir.clone(), reason: e.to_string() }]
        })?;

        // lib.rs: imports followed by source body
        let lib_content = if src.imports.is_empty() {
            src.source.clone()
        } else {
            let mut s = src.imports.join("\n");
            s.push('\n');
            s.push_str(&src.source);
            s
        };
        let lib_rs_path = src_dir.join("lib.rs");
        write_file(&lib_rs_path, &lib_content).map_err(|e| vec![e])?;
        written_files.push(PathBuf::from(format!("{crate_name}/src/lib.rs")));

        // Cargo.toml for class crate
        let is_depended_on = depended_on.contains(&crate_name);
        let class_cargo_content = generate_class_cargo(&crate_name, &src.crate_deps, &src.external_crate_deps, is_depended_on);
        let class_cargo_path = crate_dir.join("Cargo.toml");
        write_file(&class_cargo_path, &class_cargo_content).map_err(|e| vec![e])?;
        written_files.push(PathBuf::from(format!("{crate_name}/Cargo.toml")));
    }

    // Optional formatting — invoke rustfmt but never fail on non-zero exit
    if config.format {
        let rs_files: Vec<PathBuf> = written_files
            .iter()
            .filter(|p| p.extension().map_or(false, |e| e == "rs"))
            .map(|p| project_dir.join(p))
            .collect();
        if !rs_files.is_empty() {
            // Run rustfmt on each file individually to be resilient to partial failures
            for rs_file in &rs_files {
                let _ = std::process::Command::new("rustfmt")
                    .arg("--edition")
                    .arg("2021")
                    .arg(rs_file)
                    .status();
                // Silently ignore errors — formatting is best-effort
            }
        }
    }

    Ok(EmitOutput {
        project_dir,
        written_files,
        gdextension_path,
        build_file_path,
    })
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn truncate_to_major_minor(version: &str) -> String {
    let parts: Vec<&str> = version.splitn(3, '.').collect();
    if parts.len() >= 2 {
        format!("{}.{}", parts[0], parts[1])
    } else {
        version.to_string()
    }
}

fn write_file(path: &Path, content: &str) -> Result<(), EmitError> {
    std::fs::write(path, content).map_err(|e| EmitError::WriteFile {
        path: path.to_path_buf(),
        reason: e.to_string(),
    })
}

fn generate_workspace_cargo(members: &[String]) -> String {
    let mut s = String::from("[workspace]\n");
    if !members.is_empty() {
        s.push_str("members = [\n");
        for m in members {
            s.push_str(&format!("    \"{m}\",\n"));
        }
        s.push_str("]\n");
    }
    s
}

fn generate_gdextension_manifest(compat_version: &str, platforms: &[Platform]) -> String {
    let mut s = String::new();
    s.push_str("[configuration]\n");
    s.push_str(&format!("compatibility_minimum = \"{compat_version}\"\n"));
    s.push_str("\n[libraries]\n");
    for p in platforms {
        let key = format!("{}.{}.{}", p.os, p.build, p.arch);
        s.push_str(&format!("{key} = \"{}\"\n", p.lib_path));
    }
    s
}

fn generate_class_cargo(crate_name: &str, crate_deps: &[String], external_crate_deps: &[(String, String)], is_depended_on: bool) -> String {
    let mut s = String::new();
    s.push_str("[package]\n");
    s.push_str(&format!("name = \"{crate_name}\"\n"));
    s.push_str("version = \"0.1.0\"\n");
    s.push_str("edition = \"2021\"\n");
    s.push_str("\n[lib]\n");
    if is_depended_on {
        s.push_str("crate-type = [\"cdylib\", \"rlib\"]\n");
    } else {
        s.push_str("crate-type = [\"cdylib\"]\n");
    }
    s.push_str("\n[dependencies]\n");
    s.push_str("godot = { git = \"https://github.com/godot-rust/gdext\" }\n");
    for dep in crate_deps {
        let dep_name = dep.to_lowercase();
        s.push_str(&format!("{dep_name} = {{ path = \"../{dep_name}\" }}\n"));
    }
    // External version deps (deduplicated by name)
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for (name, version) in external_crate_deps {
        if seen.insert(name.as_str()) {
            s.push_str(&format!("{name} = \"{version}\"\n"));
        }
    }
    s
}
