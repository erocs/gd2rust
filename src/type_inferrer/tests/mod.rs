//! Exhaustive unit tests for the `type_inferrer` module.
//!
//! Tests are written against the specification in `docs/api/type-inferrer.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! This module is split into one file per submodule under `tests/`.

use std::path::PathBuf;
use super::{infer, InferResult, TypeError};
use crate::lexer::lex;
use crate::parser::parse;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::shared::{InferredType, Span};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn infer_str(source: &str) -> InferResult {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    infer(file, &registry)
}

pub(super) fn infer_extends(class: &str, body: &str) -> InferResult {
    let source = format!("extends {class}\n{body}");
    infer_str(&source)
}

pub(super) fn no_errors(result: &InferResult) -> bool {
    !result.diagnostics.iter().any(|d| d.is_error())
}

pub(super) fn has_error(result: &InferResult) -> bool {
    result.diagnostics.iter().any(|d| d.is_error())
}

pub(super) fn has_warning(result: &InferResult) -> bool {
    result.diagnostics.iter().any(|d| d.is_warning())
}

// ─────────────────────────────────────────────────────────────────────────────
// Submodules
// ─────────────────────────────────────────────────────────────────────────────

mod type_error_tests;
mod infer_result_tests;
mod literal_inference_tests;
mod annotation_tests;
mod math_type_tests;
mod collection_type_tests;
mod class_type_tests;
mod const_tests;
mod param_tests;
mod return_type_tests;
mod coroutine_tests;
mod virtual_method_tests;
mod type_env_tests;
mod all_nodes_annotated_tests;
mod extends_error_tests;
mod diagnostic_tests;
mod branch_widening_tests;
mod no_panic_tests;
mod binop_inference_tests;
mod unaryop_inference_tests;
mod attribute_access_tests;
mod subscript_inference_tests;
mod call_inference_tests;
mod lambda_inference_tests;
mod array_dict_literal_tests;
mod ternary_inference_tests;
mod await_tests;
mod get_node_tests;
mod self_super_tests;
mod name_resolution_tests;
mod local_var_decl_tests;
mod for_loop_tests;
mod assign_tests;
mod return_stmt_tests;
mod match_arm_tests;

// ── Phase 3 tests ─────────────────────────────────────────────────────────────
mod infer_tool_static;

// ── Phase 5 tests ─────────────────────────────────────────────────────────────
mod property_tests;

// ── Phase 6 tests ─────────────────────────────────────────────────────────────
mod string_format_tests;

// ── Phase 7 tests ─────────────────────────────────────────────────────────────
mod inner_class_method_tests;

// ── Phase 11 tests ────────────────────────────────────────────────────────────
mod narrowing_tests;
mod optional_type_tests;
mod cross_file_resolution_tests;

// ── Phase 14 tests ────────────────────────────────────────────────────────────
mod builtin_free_extended_tests;

// ── Phase 15 tests ────────────────────────────────────────────────────────────
mod builtin_geometry_constructors;

// ── Phase 16 tests ────────────────────────────────────────────────────────────
mod property_accessor_types;
mod vector4i_type;
