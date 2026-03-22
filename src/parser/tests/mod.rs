//! Exhaustive unit tests for the `parser` module.
//!
//! Each sub-module targets one area of the public API. Tests are written
//! against the specification in `docs/api/parser.md` and are expected to
//! fail to compile until the implementation exists (TDD / spec-first workflow).
//!
//! This module is split into one file per sub-module under `tests/`.

use std::path::PathBuf;
use super::{parse, ParseError};
use crate::lexer::lex;
use crate::ast::{self, StmtKind, ExprKind, BinOp, UnaryOp, AugAssignOp, Annotation, TypeExpr, MatchPattern};
use crate::shared::DiagnosticLevel;

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

fn test_file() -> PathBuf {
    PathBuf::from("test.gd")
}

/// Lex + parse `source`; panic on any lex or parse errors.
fn parse_str(source: &str) -> ast::File {
    let (tokens, lex_errs) = lex(source, test_file());
    assert!(lex_errs.is_empty(), "unexpected lex errors: {lex_errs:?}");
    let (file, parse_errs) = parse(&tokens);
    assert!(parse_errs.is_empty(), "unexpected parse errors: {parse_errs:?}");
    file
}

/// Lex + parse `source`; return (file, parse_errors). May have lex errors ignored.
fn parse_recover(source: &str) -> (ast::File, Vec<ParseError>) {
    let (tokens, _lex_errs) = lex(source, test_file());
    parse(&tokens)
}

/// Extract a func from item 0.
fn first_func(source: &str) -> ast::Func {
    let file = parse_str(source);
    file.items[0].as_func().expect("expected Func at item 0").clone()
}

/// Extract a class_var from item 0.
fn first_class_var(source: &str) -> ast::ClassVar {
    let file = parse_str(source);
    file.items[0].as_class_var().expect("expected ClassVar at item 0").clone()
}

/// Extract a signal from item 0.
fn first_signal(source: &str) -> ast::Signal {
    let file = parse_str(source);
    file.items[0].as_signal().expect("expected Signal at item 0").clone()
}

/// Extract an enum from item 0.
fn first_enum(source: &str) -> ast::GdEnum {
    let file = parse_str(source);
    file.items[0].as_enum().expect("expected Enum at item 0").clone()
}

/// Extract a const from item 0.
fn first_const(source: &str) -> ast::Const {
    let file = parse_str(source);
    file.items[0].as_const().expect("expected Const at item 0").clone()
}

/// Extract an inner class from item 0.
fn first_inner_class(source: &str) -> ast::InnerClass {
    let file = parse_str(source);
    file.items[0].as_inner_class().expect("expected InnerClass at item 0").clone()
}

// ─────────────────────────────────────────────────────────────────────────────
// Sub-modules
// ─────────────────────────────────────────────────────────────────────────────

mod parse_error_tests;
mod contract_tests;
mod file_header_tests;
mod class_var_tests;
mod annotation_tests;
mod func_tests;
mod signal_tests;
mod enum_tests;
mod const_tests;
mod inner_class_tests;
mod type_expr_tests;
mod stmt_tests;
mod expr_tests;
mod span_tests;
mod item_accessor_tests;
mod error_recovery_tests;
mod integration_tests;

// ── Phase 3 tests ─────────────────────────────────────────────────────────────
mod parse_tool_annotation;
mod parse_static_var;

// ── Phase 5 tests ─────────────────────────────────────────────────────────────
mod parse_property;

// ── Phase 6 tests ─────────────────────────────────────────────────────────────
mod parse_assert_breakpoint;

// ── Phase 8 tests ─────────────────────────────────────────────────────────────
mod parse_slice;
mod parse_chained_assign;
mod parse_export_annotations;

// ── Phase 17 tests ─────────────────────────────────────────────────────────────
mod parse_stringname;
mod parse_annotations_extended;
