//! Project Emitter — writes a collection of `GeneratedSource` values to disk as a
//! complete, buildable project. Treats source text as opaque.
//!
//! See `docs/api/emitter.md` for the full API specification.
//!
//! The only pipeline stage coupled to the build target. All frontend stages and the
//! Code Generator are target-agnostic. The current implementation targets Rust + gdext.
//!
//! # Entry point
//! ```text
//! pub fn emit(
//!     sources: Vec<GeneratedSource>,
//!     config: EmitterConfig,
//!     godot_version: &str,
//! ) -> Result<EmitOutput, Vec<EmitError>>
//! ```
//! `godot_version` must come from `ClassRegistry::godot_version()` — never hardcoded.
//! `Pipeline::run()` enforces this automatically.
//!
//! # Configuration
//! - [`EmitterConfig`] — `{ output_dir, project_name, format, platforms }`
//!   - `format: bool` — run `rustfmt` on all files after writing
//!   - `platforms: Vec<Platform>` — entries in `.gdextension` manifest;
//!     defaults to `Platform::native_defaults()` if empty
//!   - `for_test(output_dir, project_name)` — minimal config for tests, no formatting
//!
//! > **`godot_version` is absent from `EmitterConfig` by design.** It is passed
//! > separately to `emit()` and must come from `ClassRegistry::godot_version()`.
//!
//! # Types
//! - [`Platform`] — `{ os, arch, build, lib_path }`; `native_defaults(project_name)`
//!   returns Windows x86_64, Linux x86_64, macOS arm64 + x86_64
//! - [`EmitOutput`] — `{ project_dir, written_files, gdextension_path, build_file_path }`
//!
//! # Errors ([`EmitError`])
//! - `CreateDir { path, reason }`
//! - `WriteFile { path, reason }`
//! - `FormatFailed { reason }` — formatter invoked but failed; does NOT delete output
//! - `DuplicateClassName { name }` — two classes with the same name → conflicting paths
//!
//! # Output layout (Rust + gdext)
//! ```text
//! {output_dir}/
//! ├── Cargo.toml                    # workspace root; lists all class crates
//! ├── {project_name}.gdextension    # platform entries + godot_version
//! └── {class_name}/                 # one Cargo crate per class (name lowercased)
//!     ├── Cargo.toml                # deps include gdext + any crate_deps
//!     └── src/
//!         └── lib.rs                # GeneratedSource.into_full_source()
//! ```
//!
//! # Contracts
//! - `output_dir` is created if it does not exist
//! - Existing files at output paths are overwritten
//! - Format failure produces `EmitError::FormatFailed` but does not delete written files
//! - Duplicate `class_name` values → `EmitError::DuplicateClassName`
//! - On error, files already written are NOT rolled back (partial write is possible)

#[cfg(test)]
mod tests;
