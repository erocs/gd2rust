//! GDScript parser — hand-written recursive descent; produces an untyped AST.
//!
//! See `docs/api/parser.md` for the full API specification.

use crate::ast::File;
use crate::lexer::Token;
use crate::shared::{Span, Spanned, Diagnostic, DiagnosticLevel};

#[cfg(test)]
mod tests;

// ── ParseError ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub expected: String,
    pub found: String,
    pub span: Span,
}

impl ParseError {
    pub fn into_diagnostic(self) -> Diagnostic {
        Diagnostic {
            level: DiagnosticLevel::Error,
            message: self.message,
            span: self.span,
            hint: None,
        }
    }
}

// ── parse() ───────────────────────────────────────────────────────────────────

pub fn parse(_tokens: &[Spanned<Token>]) -> (File, Vec<ParseError>) {
    todo!("parser not yet implemented")
}
