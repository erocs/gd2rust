//! Pipeline orchestrator — wires all stages in order, enforces invariants, and
//! collects diagnostics into a single result.
//!
//! See `docs/api/pipeline.md` for the full API specification.
//!
//! `Pipeline::run()` is the intended entry point from the CLI, watch-mode daemon,
//! build plugin, or integration tests.
//!
//! # Types
//! - [`PipelineConfig`] — `{ registry_config, transpile_files, emitter_config }`
//!   - `transpile_files: Vec<PathBuf>` — subset to actually transpile; empty = all;
//!     separates "scan for class knowledge" from "generate output" for incremental builds
//!   - `transpile_all(registry_config, emitter_config)` — convenience constructor
//! - [`PipelineResult`] — `{ emit_output: EmitOutput, warnings: Vec<Diagnostic> }`
//!
//! # `Pipeline`
//! ```text
//! pub struct Pipeline { type_map: Box<dyn TypeMap>, api_map: Box<dyn ApiMap> }
//!
//! impl Pipeline {
//!     pub fn new(type_map: Box<dyn TypeMap>, api_map: Box<dyn ApiMap>) -> Self;
//!     pub fn run(&self, config: PipelineConfig) -> Result<PipelineResult, Vec<Diagnostic>>;
//! }
//! ```
//!
//! ## Run order and error gates
//! | Step                       | On error         | Continues? |
//! |----------------------------|------------------|------------|
//! | `ClassRegistry::build()`   | Returns `Err`    | No         |
//! | Pass 1: lex+parse all files| Adds to bag      | Yes        |
//! | Build `transpile_names`    | —                | Always     |
//! | Pass 2: infer+generate     | Adds to bag      | Yes        |
//! | Class-name resolution      | —                | Always     |
//! | After all files            | Gates on errors  | No if errors |
//! | `emit()`                   | Returns `Err`    | No         |
//!
//! ### Two-pass structure (required for correct `crate_deps`)
//! `generate()` takes `&HashSet<String>` of ALL class names being transpiled so it
//! can populate `crate_deps`. Because class names are only known after parsing, the
//! pipeline uses two passes over `transpile_files`:
//!
//! 1. **Pass 1** (all files): lex + parse; collect resolved class names into
//!    `transpile_names` (see class-name resolution below).
//! 2. **Pass 2** (all files): infer + generate using the complete `transpile_names`.
//!
//! This ensures every file sees the full set of transpiled names when computing
//! `crate_deps`, regardless of processing order.
//!
//! ### Class-name resolution step
//! After `generate()` for each file, if `GeneratedSource.class_name.is_empty()`,
//! replace it with the file's stem (`path.file_stem().to_string_lossy()`).
//! `transpile_names` is built from the *resolved* (post-fallback) class names, not
//! the raw parse output. This ensures `crate_deps` is never populated with empty
//! strings.
//!
//! ### Error class distinction
//! - **Pre-emit errors** (lex / parse / infer / generate failures): guaranteed —
//!   nothing is written to disk.
//! - **Post-write errors** (`FormatFailed` only): files are already written when this
//!   occurs; the pipeline converts `FormatFailed` to a `Warning` in
//!   `PipelineResult::warnings` rather than returning `Err`. The output is valid,
//!   just unformatted.
//!
//! ### Codegen error gating
//! Convert all `CodegenError` via `into_diagnostic()` and push to the
//! `DiagnosticBag`. Gate `emit()` on `bag.has_errors()`.
//! `CodegenError::is_fatal()` is advisory for direct `generate()` callers (e.g.,
//! unit tests) — the pipeline does not check it directly.
//!
//! The pipeline never writes to disk if any pre-emit stage produced an Error-level
//! diagnostic. Warnings never abort.
//!
//! ## Godot version consistency
//! `registry.godot_version()` is passed directly to `emit()` — no field in
//! `EmitterConfig`. This ensures the manifest version always matches the DB the
//! type information was sourced from. The pipeline also warns at startup if the
//! DB header version and the known `gdext` target version differ.
//!
//! # `rust_gdext_pipeline()`
//! Convenience constructor pre-configured with `RustGdextTypeMap` and `RustGdextApiMap`:
//! ```text
//! pub fn rust_gdext_pipeline() -> Pipeline
//! ```

#[cfg(test)]
mod tests;
