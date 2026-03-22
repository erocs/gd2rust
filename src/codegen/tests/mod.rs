//! Exhaustive unit tests for the `codegen` module.
//!
//! Tests are written against the specification in `docs/api/codegen.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! Tests are split into one file per submodule under `src/codegen/tests/`.

use std::collections::HashSet;
use std::path::PathBuf;
use super::{generate, CodegenError, GeneratedSource};
use crate::lexer::lex;
use crate::parser::parse;
use crate::type_inferrer::infer;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::shared::{Span, TypeEnvBuilder};
use crate::backends::rust_gdext::{RustGdextTypeMap, RustGdextApiMap};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Run the full pipeline (lex → parse → infer → generate) and return GeneratedSource.
/// Panics if there are inference errors or fatal codegen errors.
fn full_pipeline(source: &str) -> GeneratedSource {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    assert!(
        !infer_result.diagnostics.iter().any(|d| d.is_error()),
        "infer errors: {:?}", infer_result.diagnostics
    );
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()), "fatal codegen errors: {:?}", errors);
    src
}

/// Parse without running the type inferrer — all inferred_type slots remain None.
/// Used to construct unannotated ASTs that trigger UnannotatedNode errors.
fn parse_only(source: &str) -> crate::ast::File {
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    file
}

// ─────────────────────────────────────────────────────────────────────────────
// Submodules
// ─────────────────────────────────────────────────────────────────────────────

mod generated_source;
mod codegen_error;
mod generate_struct;
mod generate_fields;
mod generate_methods;
mod generate_signals;
mod generate_enums;
mod generate_consts;
mod generate_calls;
mod generate_imports;
mod generate_crate_deps;
mod generate_errors;
mod generate_statements;
mod generate_control_flow;

// ── Phase 3 tests ─────────────────────────────────────────────────────────────
mod generate_tool;
mod generate_onready;
mod generate_match;
mod generate_inner_class;
mod generate_static_var;
mod generate_signal_emission;

// ── Phase 4 tests ─────────────────────────────────────────────────────────────
mod generate_coroutine;

// ── Phase 5 tests ─────────────────────────────────────────────────────────────
mod generate_binary_ops;
mod generate_lambda;
mod generate_dict;
mod generate_property;

// ── Phase 6 tests ─────────────────────────────────────────────────────────────
mod generate_assert;
mod generate_string_format;

// ── Phase 7 tests ─────────────────────────────────────────────────────────────
// Inner class method tests are in generate_inner_class (extended from Phase 3)

// ── Phase 8 tests ─────────────────────────────────────────────────────────────
mod generate_slice;
mod generate_annotations_extended;

// ── Phase 11 tests ────────────────────────────────────────────────────────────
mod generate_optional;

// ── Phase 14 tests ────────────────────────────────────────────────────────────
mod generate_phase13_apis;

// ── Phase 15 tests ────────────────────────────────────────────────────────────
mod generate_geometry_apis;

// ── Phase 16 tests ────────────────────────────────────────────────────────────
mod generate_property_accessors;

// ── Phase 17 tests ────────────────────────────────────────────────────────────
mod generate_stringname;
mod generate_multiline_string;
mod generate_annotations_phase17;
mod generate_await_callable;
