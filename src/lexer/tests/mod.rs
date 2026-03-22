//! Exhaustive unit tests for the `lexer` module.
//!
//! Each sub-module targets one area of the public API. Tests are written
//! against the specification in `docs/api/lexer.md` and are expected to
//! fail to compile until the implementation exists (TDD / spec-first workflow).
//!
//! The suite is split into one file per sub-module under `src/lexer/tests/`.

use std::path::PathBuf;
use super::{lex, Token, LexError};
use crate::shared::{Span, Spanned, DiagnosticLevel};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

fn test_file() -> PathBuf {
    PathBuf::from("test.gd")
}

/// Lex `source` with `test.gd` as the file; panic on any error.
/// Returns token kinds only (discards spans).
fn tokens(source: &str) -> Vec<Token> {
    let (spanned, errors) = lex(source, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    spanned.into_iter().map(|s| s.value).collect()
}

/// Lex `source` and return full Spanned tokens; panic on any error.
fn spanned_tokens(source: &str) -> Vec<Spanned<Token>> {
    let (spanned, errors) = lex(source, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    spanned
}

/// Lex `source` and return (token kinds, errors).
fn lex_test(source: &str) -> (Vec<Token>, Vec<LexError>) {
    let (spanned, errors) = lex(source, test_file());
    (spanned.into_iter().map(|s| s.value).collect(), errors)
}

// ─────────────────────────────────────────────────────────────────────────────
// Sub-modules
// ─────────────────────────────────────────────────────────────────────────────

mod token_derive_tests;
mod lex_error_tests;
mod lex_contract_tests;
mod keyword_tests;
mod literal_tests;
mod ident_annotation_tests;
mod operator_tests;
mod delimiter_tests;
mod structure_token_tests;
mod indentation_tests;
mod comment_tests;
mod span_tests;
mod error_recovery_tests;
mod integration_tests;

// ── Phase 17 tests ─────────────────────────────────────────────────────────────
mod lex_stringname;
mod lex_triple_string;
