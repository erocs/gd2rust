# API: Pipeline (`pipeline`)

The `Pipeline` type is the top-level entry point for the entire transpiler. It wires all
stages together in the correct order, enforces invariants that individual stages cannot
(such as version consistency between the ClassRegistry and the emitted manifest), and
collects all diagnostics into a single result.

Using `Pipeline::run()` is the intended way to drive the transpiler — from the CLI, from
a watch-mode daemon, from a build plugin, or from integration tests.

---

## `PipelineConfig`

All inputs required for a complete transpiler run.

```rust
#[derive(Debug)]
pub struct PipelineConfig {
    /// Governs which .gd files to scan for user class declarations and which
    /// DB files to load. Should include ALL .gd files in the project so the
    /// registry has complete type knowledge — even for files not being transpiled.
    pub registry_config: RegistryConfig,

    /// The subset of files to actually transpile and emit output for.
    /// Must be a subset of registry_config.source_files.
    ///
    /// If empty, all files in registry_config.source_files are transpiled
    /// (convenient default for full-project runs).
    ///
    /// Use a non-empty list for incremental transpilation — e.g. transpile only
    /// `player.gd` while `enemy.gd` stays as GDScript but is still scanned so
    /// Player's field `var target: Enemy` resolves correctly.
    ///
    /// This list also drives crate_deps population: only classes whose source
    /// file is in transpile_files are added as inter-crate dependencies.
    pub transpile_files: Vec<PathBuf>,

    /// Output location and project metadata (no godot_version — derived from registry).
    pub emitter_config: EmitterConfig,
}

impl PipelineConfig {
    /// Transpile all files listed in registry_config.source_files.
    /// Equivalent to setting transpile_files = registry_config.source_files.clone().
    pub fn transpile_all(registry_config: RegistryConfig, emitter_config: EmitterConfig) -> Self;
}
```

---

## `PipelineResult`

The successful output of a pipeline run.

```rust
#[derive(Debug)]
pub struct PipelineResult {
    /// What was written to disk.
    pub emit_output: EmitOutput,

    /// All warnings collected across every stage and every file.
    /// Errors cause `Pipeline::run()` to return `Err`; warnings are surfaced here.
    pub warnings: Vec<Diagnostic>,
}
```

---

## `Pipeline`

```rust
pub struct Pipeline {
    type_map: Box<dyn TypeMap>,
    api_map: Box<dyn ApiMap>,
}

impl Pipeline {
    /// Create a pipeline with the given backend implementations.
    pub fn new(type_map: Box<dyn TypeMap>, api_map: Box<dyn ApiMap>) -> Self;

    /// Run the full transpiler pipeline.
    ///
    /// Stages run in order:
    ///   1. ClassRegistry::build()           — pre-pass over all registry source files
    ///   2. Derive transpile set             — config.transpile_files, or all source_files
    ///                                         if transpile_files is empty
    ///   3. lex() + parse()                  — for each file in the transpile set
    ///   3a. SceneMap::from_tscn()           — load <stem>.tscn alongside <stem>.gd
    ///                                         if present; silently skipped otherwise
    ///   3b. infer_with_scene_map()          — annotate AST; scene map improves
    ///                                         $Path / get_node(^"…") type resolution
    ///   4. generate(..., transpile_names)   — for each file; passes the set of
    ///                                         transpiled class names so crate_deps
    ///                                         is populated correctly
    ///   5. Gate on fatal errors             — if any errors.is_fatal(), return Err
    ///                                         without writing to disk
    ///   6. emit(..., registry.godot_version()) — write project to disk
    ///
    /// Godot version consistency is enforced here: `registry.godot_version()` is
    /// passed directly to `emit()`, so the manifest version always matches the DB
    /// the type information was sourced from.
    ///
    /// Returns Err if any stage produces fatal diagnostics. Non-fatal issues
    /// (Variant fallbacks, UnsupportedConstruct) are collected in
    /// `PipelineResult::warnings` and do not prevent output.
    pub fn run(&self, config: PipelineConfig) -> Result<PipelineResult, Vec<Diagnostic>>;
}
```

### Run order and error gates

| Step | On error | Continues? |
|------|----------|-----------|
| `ClassRegistry::build()` | Returns `Err` immediately | No — unresolvable base classes make inference meaningless |
| `lex()` per file | Adds errors to bag | Yes — best-effort token stream passed to parser |
| `parse()` per file | Adds errors to bag | Yes — partial AST passed to inferrer |
| Scene map loading | No error produced | Yes — missing `.tscn` is silently skipped |
| `infer_with_scene_map()` per file | Adds errors to bag | Yes — Variant fallbacks keep output valid |
| `generate()` per file | Adds errors to bag | Yes — `UnsupportedConstruct` emits TODO comments |
| After all files processed | Checks bag for errors | No if errors — does not call `emit()` |
| `emit()` | Returns `Err` | No |

The pipeline never writes to disk if any earlier stage produced an Error-level diagnostic.
This prevents partial or malformed output being written and mistaken for a valid build.

---

## Design Notes

### `class_name`-absent files and `stem_to_pascal_case`

When a GDScript file has no `class_name` declaration, `generate()` emits the sentinel
`__GdClass` in place of the class name throughout the generated source. After
`generate()` returns, the pipeline replaces every occurrence of `__GdClass` using
`stem_to_pascal_case(file_stem)`:

```
"my_player"   → "MyPlayer"
"squash_main" → "SquashMain"
"mob"         → "Mob"
```

The replacement is applied to `GeneratedSource.class_name`, `.source`, and `.imports`
before the source is forwarded to `emit()`.

---

## `rust_gdext_pipeline()`

Convenience constructor for the standard Rust + gdext backend.

```rust
/// Create a Pipeline pre-configured with RustGdextTypeMap and RustGdextApiMap.
pub fn rust_gdext_pipeline() -> Pipeline {
    Pipeline::new(
        Box::new(RustGdextTypeMap),
        Box::new(RustGdextApiMap),
    )
}
```

---

## Example Usage in Tests

```rust
#[test]
fn test_pipeline_run_produces_output() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = PathBuf::from("tests/fixtures/basic_class.gd");

    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![fixture]),
        transpile_files: vec![],  // empty = transpile all
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "test_game"),
    };

    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.emit_output.project_dir.exists());
    assert!(result.emit_output.build_file_path.exists());
}

#[test]
fn test_pipeline_version_in_manifest_matches_registry() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = PathBuf::from("tests/fixtures/basic_class.gd");

    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![fixture]),
        transpile_files: vec![],  // empty = transpile all
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "test_game"),
    };

    rust_gdext_pipeline().run(config).unwrap();

    // The registry is built with the bundled DB (Godot 4.6.1).
    // The manifest must reflect that same version — not a hardcoded string.
    let manifest = std::fs::read_to_string(
        dir.path().join("test_game.gdextension")
    ).unwrap();
    // Build the registry independently to get the expected version string.
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(manifest.contains(registry.godot_version()));
}

#[test]
fn test_pipeline_error_does_not_write_output() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "test_game"),
    };

    let result = rust_gdext_pipeline().run(config);
    assert!(result.is_err());
    // Output directory should be empty — no partial write
    assert!(dir.path().read_dir().unwrap().next().is_none());
}

#[test]
fn test_pipeline_warnings_do_not_cause_failure() {
    let dir = tempfile::tempdir().unwrap();
    // A file with an unresolvable type produces a warning, not an error
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/unresolvable_type.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "test_game"),
    };

    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(!result.warnings.is_empty());
    assert!(result.emit_output.project_dir.exists());
}

#[test]
fn test_pipeline_collects_errors_from_all_files() {
    // Two files both have errors — pipeline reports all of them, not just the first
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            PathBuf::from("tests/fixtures/errors/unknown_base_2.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "test_game"),
    };

    let errors = rust_gdext_pipeline().run(config).unwrap_err();
    assert!(errors.len() >= 2);
}
```
