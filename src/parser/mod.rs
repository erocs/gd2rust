//! GDScript parser — hand-written recursive descent; produces an untyped AST.
//!
//! See `docs/api/parser.md` for the full API specification.
//!
//! All `inferred_*` fields on AST nodes are `None` after parsing; they are filled by
//! the Type Inferrer. The parser has no class knowledge.
//!
//! # Entry point
//! ```text
//! pub fn parse(tokens: &[Spanned<Token>]) -> (ast::File, Vec<ParseError>)
//! ```
//! - Token stream must end with `Token::Eof`
//! - Always returns a valid `ast::File` (possibly empty) — never panics
//! - Error recovery: panic-mode — skips to next `Newline` or `Dedent` and continues;
//!   partial AST is useful for subsequent error reporting
//!
//! # Contracts
//! - `ast::File` nodes carry spans matching the original token spans
//! - All `inferred_*` fields are `None`; `Func.is_virtual` is `false`; `Func.virtual_trait` is `None`
//! - `Func.is_coroutine` is set to `true` if any [`ast::ExprKind::Await`] appears anywhere
//!   in the function body (recursive through nested blocks); this is a syntactic property
//!   requiring no type information
//!
//! # Errors
//! - [`ParseError`] — `{ message, span, expected: Vec<String>, found: String }`
//!   `.into_diagnostic()` converts to [`Diagnostic`]

#[cfg(test)]
mod tests;
