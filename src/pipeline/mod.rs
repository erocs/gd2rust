//! Pipeline orchestrator — wires all stages in order, enforces invariants, and
//! collects diagnostics into a single result.
//!
//! See `docs/api/pipeline.md` for the full API specification.

use std::path::PathBuf;
use crate::class_registry::RegistryConfig;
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
}

impl Pipeline {
    pub fn new(type_map: Box<dyn TypeMap>, api_map: Box<dyn ApiMap>) -> Self {
        Pipeline { type_map, api_map }
    }

    pub fn run(&self, _config: PipelineConfig) -> Result<PipelineResult, Vec<Diagnostic>> {
        todo!("pipeline not yet implemented")
    }
}

// ── rust_gdext_pipeline() ─────────────────────────────────────────────────────

pub fn rust_gdext_pipeline() -> Pipeline {
    use crate::backends::rust_gdext::{RustGdextTypeMap, RustGdextApiMap};
    Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
}
