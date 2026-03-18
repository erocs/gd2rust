//! GDScript lexer — converts raw source text into a flat token stream.
//!
//! See `docs/api/lexer.md` for the full API specification.

use std::path::PathBuf;
use crate::shared::{Span, Spanned, Diagnostic};

#[cfg(test)]
mod tests;

// ── Token ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    BoolLit(bool),
    Null,

    // Identifiers & annotations
    Ident(String),
    Annotation(String),

    // Keywords
    And,
    As,
    Assert,
    Await,
    Break,
    ClassName,
    Class,
    Const,
    Continue,
    Elif,
    Else,
    Enum,
    Extends,
    For,
    Func,
    If,
    In,
    Is,
    Match,
    Not,
    Or,
    Pass,
    Return,
    SelfKw,
    Signal,
    Static,
    Super,
    Var,
    Void,
    While,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,
    Amp,
    Pipe,
    Caret,
    Tilde,
    LtLt,
    GtGt,

    // Comparison
    EqEq,
    BangEq,
    Lt,
    Gt,
    LtEq,
    GtEq,

    // Assignment
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    AmpEq,
    PipeEq,
    CaretEq,

    // Delimiters
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Dot,
    DotDot,
    Colon,
    Arrow,
    ColonEq,
    Dollar,

    // Structure
    Newline,
    Indent,
    Dedent,
    Nl,
    Eof,
}

// ── LexError ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl LexError {
    pub fn into_diagnostic(self) -> Diagnostic {
        Diagnostic::error(self.message, self.span)
    }
}

// ── PartialEq helpers ─────────────────────────────────────────────────────────

/// Allow `spanned_token == Token::Variant` comparisons.
///
/// Tests use `toks.iter().any(|t| *t == Token::Func)` where `t: &&Spanned<Token>`,
/// `*t: &Spanned<Token>`. Rust desugars `*t == Token::Func` as
/// `<Spanned<Token> as PartialEq<Token>>::eq(t, &Token::Func)`.
impl PartialEq<Token> for Spanned<Token> {
    fn eq(&self, other: &Token) -> bool {
        &self.value == other
    }
}

// ── lex() ─────────────────────────────────────────────────────────────────────

pub fn lex(_source: &str, _file: PathBuf) -> (Vec<Spanned<Token>>, Vec<LexError>) {
    todo!("lexer not yet implemented")
}
