# API: Project Emitter (`emitter`)

Writes a collection of `GeneratedSource` values to disk as a complete, buildable project.
Treats source text as opaque — it does not parse or validate the content, only write it
to the correct paths and generate the surrounding project files.

---

## `EmitterConfig`

Configuration for a single emit run.

```rust
#[derive(Debug, Clone)]
pub struct EmitterConfig {
    /// Root directory where the output project will be written.
    pub output_dir: PathBuf,

    /// Name of the extension project (used for Cargo workspace name,
    /// .gdextension filename, crate names, etc.).
    pub project_name: String,

    /// If true, run the target formatter (rustfmt, dotnet format, etc.)
    /// on all generated files after writing.
    pub format: bool,

    /// Target platforms to include in the .gdextension manifest.
    /// Defaults to the standard native set if empty.
    pub platforms: Vec<Platform>,
}

impl EmitterConfig {
    /// Minimal config for tests: writes to a temp dir, no formatting.
    pub fn for_test(output_dir: PathBuf, project_name: &str) -> Self;
}
```

> **Note:** `godot_version` is intentionally absent from `EmitterConfig`. It is passed
> separately to `emit()` and should always be derived from `ClassRegistry::godot_version()`
> to prevent the manifest version and the type-information source from diverging. The
> `Pipeline::run()` orchestrator enforces this automatically.

---

## `Platform`

A platform entry in the `.gdextension` manifest.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Platform {
    /// e.g. "windows", "linux", "macos", "web"
    pub os: String,
    /// e.g. "x86_64", "arm64", "wasm32"
    pub arch: String,
    /// e.g. "debug", "release"
    pub build: String,
    /// Relative path from the Godot project root to the library file.
    /// e.g. "res://bin/my_ext.dll"
    pub lib_path: String,
}

impl Platform {
    /// Returns the standard native platforms (Windows x86_64, Linux x86_64, macOS arm64+x86_64).
    pub fn native_defaults(project_name: &str) -> Vec<Platform>;
}
```

---

## `EmitOutput`

Describes what was written to disk.

```rust
#[derive(Debug, Clone)]
pub struct EmitOutput {
    /// Root directory of the emitted project.
    pub project_dir: PathBuf,
    /// All files written, relative to `project_dir`.
    pub written_files: Vec<PathBuf>,
    /// Path to the .gdextension manifest.
    pub gdextension_path: PathBuf,
    /// Path to the workspace Cargo.toml (or equivalent build file).
    pub build_file_path: PathBuf,
}
```

---

## `EmitError`

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum EmitError {
    /// Could not create a directory.
    CreateDir { path: PathBuf, reason: String },
    /// Could not write a file.
    WriteFile { path: PathBuf, reason: String },
    /// The formatter was invoked but failed.
    FormatFailed { reason: String },
    /// Two classes have the same name, which would produce conflicting output paths.
    DuplicateClassName { name: String },
}

impl EmitError {
    pub fn into_diagnostic(self) -> Diagnostic;
}
```

---

## `emit()`

```rust
/// Write generated sources and project files to disk.
///
/// `sources`       — output of one or more `generate()` calls, one per class
/// `config`        — output location and project metadata
/// `godot_version` — Godot version string written into the .gdextension manifest.
///                   Must be derived from `ClassRegistry::godot_version()` to ensure
///                   the manifest matches the API the code was generated against.
///                   e.g. "4.6.1". Truncated to `major.minor` in the manifest
///                   (e.g. `"4.6.1"` → `"4.6"`).
///
/// Creates `config.output_dir` if it does not exist.
/// Returns Err if any file write fails, if class names collide, or if formatting fails.
/// A formatting failure does not delete already-written files.
/// On error, files already written are NOT rolled back.
pub fn emit(
    sources: Vec<GeneratedSource>,
    config: EmitterConfig,
    godot_version: &str,
) -> Result<EmitOutput, Vec<EmitError>>;
```

### Output layout (Rust + gdext backend)

```
{output_dir}/
├── Cargo.toml                          # workspace root
├── {project_name}.gdextension
└── {class_name}/                       # one crate per class (lowercased)
    ├── Cargo.toml
    └── src/
        └── lib.rs                      # GeneratedSource.into_full_source()
```

> **Note:** Class directory names, crate names, and package names are derived from
> `class_name.to_lowercase()`. For example, `"MyBoss"` is emitted to `myboss/`.

### Contract

- `output_dir` is created if it does not exist
- If a file already exists at an output path it is overwritten
- If `config.format` is true, the formatter is run after all files are written;
  a format failure produces `EmitError::FormatFailed` (an `Err` return) but does not
  delete already-written output
- `GeneratedSource` values with duplicate `class_name` produce `EmitError::DuplicateClassName`
- The `.gdextension` manifest includes one entry per `Platform` in `config.platforms`;
  if `config.platforms` is empty, `Platform::native_defaults` is used
- The `godot_version` string is truncated to `major.minor` before being written to the
  `.gdextension` manifest (e.g. `"4.6.1"` → `"4.6"`)
- `crate_deps` entries that name a class absent from `sources` are written as path
  dependencies without validation — the resulting workspace will not compile until that
  crate is provided separately. No error is produced.
- `GeneratedSource` values with an empty `class_name` have undefined behavior; callers
  must ensure `class_name` is non-empty before calling `emit()`. Passing an empty
  `class_name` may produce garbage output paths or `EmitError::WriteFile`.
- Paths in `EmitOutput::written_files` are relative to `project_dir`

---

## Example Usage in Tests

```rust
fn make_source(class_name: &str, source: &str) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: vec![],
        crate_deps: vec![],
    }
}

#[test]
fn test_emit_creates_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "// generated")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(sources, config, "4.6.1").unwrap();

    assert!(output.build_file_path.exists());
    let cargo = std::fs::read_to_string(&output.build_file_path).unwrap();
    assert!(cargo.contains("[workspace]"));
    assert!(cargo.contains("player"));
}

#[test]
fn test_emit_creates_gdextension_manifest_with_version() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();

    assert!(output.gdextension_path.exists());
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(manifest.contains("windows.release.x86_64"));
    assert!(manifest.contains("4.6"));
}

#[test]
fn test_emit_class_source_at_expected_path() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![GeneratedSource {
        class_name: "Enemy".into(),
        source: "pub struct Enemy {}".into(),
        imports: vec!["use godot::prelude::*;".into()],
        crate_deps: vec![],
    }];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
    let output = emit(sources, config, "4.6.1").unwrap();

    let lib_rs = dir.path().join("enemy").join("src").join("lib.rs");
    assert!(lib_rs.exists());
    let content = std::fs::read_to_string(&lib_rs).unwrap();
    assert!(content.contains("use godot::prelude::*;"));
    assert!(content.contains("pub struct Enemy {}"));
}

#[test]
fn test_emit_crate_dep_added_to_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![GeneratedSource {
        class_name: "Player".into(),
        source: "// player references enemy".into(),
        imports: vec![],
        crate_deps: vec!["Enemy".into()],
    }];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
    emit(sources, config, "4.6.1").unwrap();

    let cargo = std::fs::read_to_string(
        dir.path().join("player").join("Cargo.toml")
    ).unwrap();
    assert!(cargo.contains("enemy"));
    assert!(cargo.contains("path ="));
}

#[test]
fn test_emit_duplicate_class_name_is_error() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source("Player", ""),
        make_source("Player", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
    let result = emit(sources, config, "4.6.1");
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err()[0],
        EmitError::DuplicateClassName { .. }
    ));
}
```
