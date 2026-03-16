# API: Lexer (`lexer`)

Converts a raw GDScript source string into a flat token stream. Indentation changes
are materialized as `Indent` and `Dedent` tokens so the parser never inspects whitespace.

---

## `Token`

Every distinct token kind in GDScript.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // ── Literals ─────────────────────────────────────────────────────────────
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),      // contents with escape sequences resolved
    /// True / False keywords (also usable as literals)
    BoolLit(bool),
    Null,

    // ── Identifiers & annotations ─────────────────────────────────────────────
    Ident(String),
    Annotation(String),     // @export, @tool, @onready, @export_range, etc.
                            // stored without the leading @

    // ── Keywords ─────────────────────────────────────────────────────────────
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
    SelfKw,     // `self` (kw suffix avoids clash with Rust keyword)
    Signal,
    Static,
    Super,
    Var,
    Void,
    While,

    // ── Operators ────────────────────────────────────────────────────────────
    Plus,           // +
    Minus,          // -
    Star,           // *
    Slash,          // /
    Percent,        // %
    StarStar,       // **
    Amp,            // &
    Pipe,           // |
    Caret,          // ^
    Tilde,          // ~
    LtLt,           // <<
    GtGt,           // >>

    // Comparison
    EqEq,           // ==
    BangEq,         // !=
    Lt,             // <
    Gt,             // >
    LtEq,           // <=
    GtEq,           // >=

    // Assignment
    Eq,             // =
    PlusEq,         // +=
    MinusEq,        // -=
    StarEq,         // *=
    SlashEq,        // /=
    PercentEq,      // %=
    AmpEq,          // &=
    PipeEq,         // |=
    CaretEq,        // ^=

    // ── Delimiters ───────────────────────────────────────────────────────────
    LParen,         // (
    RParen,         // )
    LBracket,       // [
    RBracket,       // ]
    LBrace,         // {
    RBrace,         // }
    Comma,          // ,
    Dot,            // .
    DotDot,         // ..  (range)
    Colon,          // :
    Arrow,          // ->  (return type)
    ColonEq,        // :=  (inferred assignment)
    Dollar,         // $   (get_node shorthand prefix; next token is Ident)

    // ── Structure ────────────────────────────────────────────────────────────
    Newline,        // logical end of statement
    Indent,         // indentation increased
    Dedent,         // indentation decreased
    Nl,             // blank line or line continuation (not a statement boundary)
    Eof,
}
```

> **Note on `$` and `%UniqueNode`:** Both shorthands reuse existing tokens.
> `Dollar` followed by `Ident` → parser produces `ExprKind::GetNode`.
> `Percent` followed by `Ident` at the start of an expression → parser produces
> `ExprKind::UniqueNode`. `Percent` in an infix position remains the modulo operator.
> The lexer emits `Percent` in both cases; disambiguation is purely positional in the parser.

---

## `LexError`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl LexError {
    pub fn into_diagnostic(self) -> Diagnostic;
}
```

---

## `lex()`

```rust
/// Tokenize a GDScript source string.
///
/// Always returns a token stream. Errors are collected rather than aborting,
/// allowing the parser to see as many tokens as possible and report multiple errors.
///
/// The token stream always ends with `Token::Eof`.
/// `INDENT`/`DEDENT` tokens are emitted for indentation changes.
/// The `file` path is embedded in all `Span` values for error reporting.
pub fn lex(source: &str, file: PathBuf) -> (Vec<Spanned<Token>>, Vec<LexError>);
```

### Contract

- The returned token stream is never empty (always contains at least `Eof`)
- On a source with no errors, the errors `Vec` is empty
- On a source with errors, the token stream contains best-effort tokens around the
  error sites; the pipeline continues and collects further errors
- Every token's `span.file` matches the `file` argument
- `Indent`/`Dedent` tokens are always balanced in a well-formed source;
  unbalanced indentation produces a `LexError`

---

## Example Usage in Tests

```rust
use crate::lexer::lex;
use crate::shared::Spanned;

fn tokens(source: &str) -> Vec<Token> {
    let (spanned, errors) = lex(source, PathBuf::from("test.gd"));
    assert!(errors.is_empty(), "unexpected lex errors: {:?}", errors);
    spanned.into_iter().map(|s| s.value).collect()
}

#[test]
fn test_lex_func_keyword() {
    assert_eq!(tokens("func"), vec![Token::Func, Token::Eof]);
}

#[test]
fn test_lex_indent_dedent() {
    assert_eq!(
        tokens("if true:\n    pass\n"),
        vec![
            Token::If, Token::BoolLit(true), Token::Colon, Token::Newline,
            Token::Indent,
            Token::Pass, Token::Newline,
            Token::Dedent,
            Token::Eof,
        ]
    );
}

#[test]
fn test_lex_annotation() {
    assert_eq!(
        tokens("@export"),
        vec![Token::Annotation("export".into()), Token::Eof]
    );
}

#[test]
fn test_lex_string_literal() {
    let (tokens, errors) = lex(r#""hello world""#, PathBuf::from("test.gd"));
    assert!(errors.is_empty());
    assert_eq!(tokens[0].value, Token::StringLit("hello world".into()));
}

#[test]
fn test_lex_invalid_char_recovers() {
    let (tokens, errors) = lex("var x = `", PathBuf::from("test.gd"));
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("unexpected character"));
    // token stream still contains var, ident, eq, eof
    let kinds: Vec<_> = tokens.iter().map(|s| &s.value).collect();
    assert!(kinds.contains(&&Token::Var));
}
```
