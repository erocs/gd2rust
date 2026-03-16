//! GDScript lexer — converts raw source text into a flat token stream.
//!
//! See `docs/api/lexer.md` for the full API specification.
//!
//! Indentation changes are materialised as [`Token::Indent`] and [`Token::Dedent`] so
//! the parser never inspects whitespace. Logical line endings emit [`Token::Newline`];
//! blank lines and continuations emit [`Token::Nl`].
//!
//! # Entry point
//! ```text
//! pub fn lex(source: &str, file: PathBuf) -> (Vec<Spanned<Token>>, Vec<LexError>)
//! ```
//! - Always returns a non-empty stream ending with [`Token::Eof`]
//! - Error-recovery mode: collects all errors rather than stopping at the first one;
//!   the token stream contains best-effort tokens around error sites
//! - Every token's `span.file` matches the `file` argument
//!
//! # Token variants (see [`Token`])
//! ## Literals
//! `IntLit(i64)`, `FloatLit(f64)`, `StringLit(String)`, `BoolLit(bool)`, `Null`
//!
//! ## Identifiers & annotations
//! `Ident(String)`, `Annotation(String)` — stored without the leading `@`
//!
//! ## Keywords
//! `And`, `As`, `Assert`, `Await`, `Break`, `ClassName`, `Class`, `Const`, `Continue`,
//! `Elif`, `Else`, `Enum`, `Extends`, `For`, `Func`, `If`, `In`, `Is`, `Match`,
//! `Not`, `Or`, `Pass`, `Return`, `SelfKw`, `Signal`, `Static`, `Super`, `Var`, `Void`, `While`
//!
//! ## Operators
//! Arithmetic: `Plus`, `Minus`, `Star`, `Slash`, `Percent`, `StarStar`
//! Bitwise: `Amp`, `Pipe`, `Caret`, `Tilde`, `LtLt`, `GtGt`
//! Comparison: `EqEq`, `BangEq`, `Lt`, `Gt`, `LtEq`, `GtEq`
//! Assignment: `Eq`, `PlusEq`, `MinusEq`, `StarEq`, `SlashEq`, `PercentEq`,
//!   `AmpEq`, `PipeEq`, `CaretEq`
//!
//! ## Delimiters
//! `LParen`, `RParen`, `LBracket`, `RBracket`, `LBrace`, `RBrace`,
//! `Comma`, `Dot`, `DotDot`, `Colon`, `Arrow`, `ColonEq`, `Dollar`
//!
//! ## Structure
//! `Newline`, `Indent`, `Dedent`, `Nl`, `Eof`
//!
//! ## `$` and `%UniqueNode` disambiguation
//! The lexer emits `Dollar` and `Percent` in both shorthand and operator positions.
//! Disambiguation (`GetNode` vs modulo, `UniqueNode` vs modulo) is purely positional
//! and handled by the parser.
//!
//! # Errors
//! - [`LexError`] — `{ message, span }`; `.into_diagnostic()` converts to [`Diagnostic`]

#[cfg(test)]
mod tests;
