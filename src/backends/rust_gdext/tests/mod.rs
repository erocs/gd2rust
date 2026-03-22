//! Exhaustive tests for the `backends/rust_gdext` module.
//!
//! Tests are written against the specification in `docs/api/type-map.md`,
//! `docs/api/api-map.md`, and the module doc in `backends/rust_gdext/mod.rs`.
//! Expected to fail to compile until the implementation exists (TDD / spec-first workflow).
//!
//! **Scope of this file:**
//! - `RustGdextTypeMap` struct: construction, Send, Sync, TypeMap impl accessible here
//! - `RustGdextApiMap` struct: construction, Send, Sync, ApiMap impl accessible here
//! - `rust_gdext_pipeline()` as defined in *this* module
//! - Cross-cutting consistency between TypeMap and ApiMap outputs
//! - Full-pipeline integration producing expected Rust + gdext output patterns
//!
//! Exhaustive type-mapping tests live in `src/type_map/tests.rs`.
//! Exhaustive API-mapping tests live in `src/api_map/tests.rs`.
//! Pipeline orchestration tests live in `src/pipeline/tests.rs`.
//!
//! Tests are split across submodules in this directory.

use std::path::PathBuf;
use super::{RustGdextTypeMap, RustGdextApiMap, rust_gdext_pipeline};
use crate::shared::InferredType;
use crate::type_map::TypeMap;
use crate::api_map::ApiMap;
use crate::pipeline::{Pipeline, PipelineConfig};
use crate::class_registry::RegistryConfig;
use crate::emitter::EmitterConfig;

mod rust_gdext_type_map_struct;
mod rust_gdext_api_map_struct;
mod rust_gdext_api_map_method_calls;
mod rust_gdext_pipeline_fn;
mod backend_consistency;
mod integration;

// ── Phase 3 tests ─────────────────────────────────────────────────────────────
mod rust_gdext_api_map_signal_ops;

// ── Phase 5 tests ─────────────────────────────────────────────────────────────
mod rust_gdext_api_map_method_coverage;
mod cli_wiring_tests;

// ── Phase 9 tests ─────────────────────────────────────────────────────────────
mod packed_array_pipeline;

// ── Phase 10 tests ────────────────────────────────────────────────────────────
mod io_pipeline;

// ── Phase 12 tests ────────────────────────────────────────────────────────────
mod node2d_pipeline;
mod character_body_pipeline;

// ── Phase 13 tests ────────────────────────────────────────────────────────────
mod rigid_body_pipeline;
mod audio_player_pipeline;

// ── Phase 14 tests ────────────────────────────────────────────────────────────
mod color_pipeline;
