//! Exhaustive unit tests for the `emitter` module.
//!
//! Tests are written against the specification in `docs/api/emitter.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! This module is split into submodules under `tests/` for maintainability.

use std::path::PathBuf;
use super::*;
use crate::codegen::GeneratedSource;

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn make_source(class_name: &str, source: &str) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: vec![],
    }
}

pub(super) fn make_source_with_imports(class_name: &str, source: &str, imports: Vec<&str>) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: imports.into_iter().map(String::from).collect(),
        crate_deps: vec![],
        external_crate_deps: vec![],
    }
}

pub(super) fn make_source_with_deps(class_name: &str, source: &str, deps: Vec<&str>) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: vec![],
        crate_deps: deps.into_iter().map(String::from).collect(),
        external_crate_deps: vec![],
    }
}

pub(super) fn make_source_with_external_deps(class_name: &str, source: &str, ext_deps: Vec<(&str, &str)>) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: ext_deps.into_iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Submodules
// ─────────────────────────────────────────────────────────────────────────────

mod emitter_config_tests;
mod platform_tests;
mod emit_output_tests;
mod emit_error_tests;
mod emit_dir_creation_tests;
mod workspace_cargo_tests;
mod gdextension_manifest_tests;
mod class_lib_rs_tests;
mod class_cargo_toml_tests;
mod emit_error_cases_tests;
mod written_files_tests;
mod format_tests;
mod emit_edge_case_tests;
mod emit_spec_examples;
