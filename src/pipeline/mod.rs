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
//! | `lex()` per file           | Adds to bag      | Yes        |
//! | `parse()` per file         | Adds to bag      | Yes        |
//! | `infer()` per file         | Adds to bag      | Yes        |
//! | `generate()` per file      | Adds to bag      | Yes        |
//! | After all files            | Gates on errors  | No if errors |
//! | `emit()`                   | Returns `Err`    | No         |
//!
//! The pipeline never writes to disk if any earlier stage produced an Error-level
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
