//! Exhaustive unit tests for the `ast` module.
//!
//! Tests are written against the specification in `docs/api/ast.md` and are
//! expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! Since `ast` is a pure data module (no parsing logic), tests construct
//! AST nodes directly and verify field values, accessor methods, and derive
//! traits. No source-text parsing is performed here.
//!
//! This module is split into one file per submodule under `tests/`.

use super::*;
use crate::shared::{Span, Spanned, InferredType};

// ─────────────────────────────────────────────────────────────────────────────
// Test helpers
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn sp() -> Span {
    Span::dummy()
}

pub(super) fn spd<T>(v: T) -> Spanned<T> {
    Spanned::dummy(v)
}

/// Minimal `IntLit` expression with a dummy span and no inferred type.
pub(super) fn int_expr(n: i64) -> Expr {
    Expr { span: sp(), inferred_type: None, kind: ExprKind::IntLit(n) }
}

/// Minimal `BoolLit` expression.
pub(super) fn bool_expr(b: bool) -> Expr {
    Expr { span: sp(), inferred_type: None, kind: ExprKind::BoolLit(b) }
}

/// Minimal `Name` expression.
pub(super) fn name_expr(s: &str) -> Expr {
    Expr { span: sp(), inferred_type: None, kind: ExprKind::Name(s.to_string()) }
}

/// Minimal `Pass` statement.
pub(super) fn pass_stmt() -> Stmt {
    Stmt { span: sp(), kind: StmtKind::Pass }
}

// ─────────────────────────────────────────────────────────────────────────────
// Submodules
// ─────────────────────────────────────────────────────────────────────────────

mod file_tests;
mod item_tests;
mod class_var_tests;
mod func_tests;
mod param_tests;
mod signal_tests;
mod enum_tests;
mod const_tests;
mod inner_class_tests;
mod type_expr_tests;
mod annotation_tests;
mod stmt_tests;
mod if_stmt_tests;
mod for_stmt_tests;
mod while_stmt_tests;
mod match_stmt_tests;
mod assign_tests;
mod var_decl_tests;
mod expr_tests;
mod bin_op_tests;
mod unary_op_tests;
mod aug_assign_op_tests;
