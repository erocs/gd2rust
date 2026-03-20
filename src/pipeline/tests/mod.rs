//! Exhaustive tests for the `pipeline` module.
//!
//! Tests are written against the specification in `docs/api/pipeline.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! Tests are split across submodules in this directory.

use std::path::PathBuf;
use super::*;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::emitter::EmitterConfig;

mod pipeline_config_tests;
mod pipeline_result_tests;
mod pipeline_constructor_tests;
mod run_success_tests;
mod run_version_consistency_tests;
mod run_registry_error_tests;
mod run_error_gate_tests;
mod run_warning_tests;
mod run_transpile_all_tests;
mod run_incremental_tests;
mod run_class_name_tests;
mod run_idempotency_tests;
mod run_emit_output_tests;
mod run_transpile_filter_tests;
mod run_construct_fidelity_tests;

// ── Phase 5 tests ─────────────────────────────────────────────────────────────
mod run_cargo_check_tests;
