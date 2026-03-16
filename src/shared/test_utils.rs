//! Test helpers for the `shared` module.
//!
//! Available under `#[cfg(test)]` only — never compiled into release builds.
//! Use these from any pipeline stage's unit tests via:
//!
//! ```rust
//! use crate::shared::test_utils::*;
//! ```

use std::path::PathBuf;
use super::{Span, Diagnostic, DiagnosticBag};

/// Build a `Span` at `(line, col)` in the fake file `"test.gd"`, with `len = 1`.
pub fn span(line: u32, col: u32) -> Span {
    Span::new(PathBuf::from("test.gd"), line, col, 1)
}

/// Build a `Diagnostic::Error` with a dummy span.
pub fn err(msg: &str) -> Diagnostic {
    Diagnostic::error(msg, Span::dummy())
}

/// Assert that `bag` contains exactly `n` errors; panics with a clear message if not.
#[track_caller]
pub fn assert_error_count(bag: &DiagnosticBag, n: usize) {
    let actual = bag.error_count();
    assert_eq!(
        actual, n,
        "expected {n} error(s), got {actual}; errors: {:?}",
        bag.errors().map(|d| &d.message).collect::<Vec<_>>(),
    );
}

/// Assert that `bag` contains at least one error whose message contains `substr`;
/// panics with a diagnostic dump if none match.
#[track_caller]
pub fn assert_has_error(bag: &DiagnosticBag, substr: &str) {
    let found = bag.errors().any(|d| d.message.contains(substr));
    assert!(
        found,
        "no error message contains {substr:?}; errors: {:?}",
        bag.errors().map(|d| &d.message).collect::<Vec<_>>(),
    );
}
