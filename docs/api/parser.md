# API: Parser (`parser`)

Converts a token stream into an untyped AST. All `inferred_*` fields on AST nodes are
`None` after parsing; they are filled by the Type Inferrer.

---

## `ParseError`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
    /// What the parser expected at this position.
    pub expected: Vec<String>,
    /// What it actually found.
    pub found: String,
}

impl ParseError {
    pub fn into_diagnostic(self) -> Diagnostic;
}
```

---

## `parse()`

```rust
/// Parse a token stream into an AST.
///
/// Always returns an `ast::File`. On error, the returned file is a best-effort
/// partial parse — later items may be missing if recovery failed. Errors are
/// collected and returned alongside the partial result.
///
/// The token stream must end with `Token::Eof`.
pub fn parse(tokens: &[Spanned<Token>]) -> (ast::File, Vec<ParseError>);
```

### Contract

- Always returns a valid `ast::File` (possibly empty) — never panics
- A non-empty errors `Vec` means the source was syntactically invalid
- `ast::File` nodes carry spans matching the original token spans
- All `inferred_*` fields on returned nodes are `None`
- `Func.is_virtual` and `Func.virtual_trait` are both `false`/`None` —
  the parser has no class knowledge
- `Func.is_coroutine` is `true` if any `Await` expression appears anywhere in
  the function body (checked recursively through nested blocks); `false` otherwise.
  This is a syntactic property requiring no type information.

---

## Example Usage in Tests

```rust
fn parse_str(source: &str) -> ast::File {
    let (tokens, lex_errs) = lex(source, PathBuf::from("test.gd"));
    assert!(lex_errs.is_empty());
    let (file, parse_errs) = parse(&tokens);
    assert!(parse_errs.is_empty(), "parse errors: {:?}", parse_errs);
    file
}

#[test]
fn test_parse_extends() {
    let file = parse_str("extends Node2D\n");
    assert_eq!(file.extends.as_ref().map(|s| s.value.as_str()), Some("Node2D"));
}

#[test]
fn test_parse_func_signature() {
    let file = parse_str("func take_damage(amount: int) -> void:\n    pass\n");
    let func = file.items[0].as_func().unwrap();
    assert_eq!(func.name.value, "take_damage");
    assert_eq!(func.params.len(), 1);
    assert_eq!(func.params[0].name.value, "amount");
    assert!(matches!(
        func.params[0].type_hint,
        Some(TypeExpr::Named(ref s)) if s.value == "int"
    ));
    assert!(func.inferred_return_type.is_none()); // not yet inferred
}

#[test]
fn test_parse_var_with_annotation() {
    let file = parse_str("@export var speed: float = 200.0\n");
    let var = file.items[0].as_class_var().unwrap();
    assert_eq!(var.name.value, "speed");
    assert!(var.annotations.contains(&Annotation::Export));
}

#[test]
fn test_parse_signal() {
    let file = parse_str("signal health_changed(old_val: int, new_val: int)\n");
    let sig = file.items[0].as_signal().unwrap();
    assert_eq!(sig.name.value, "health_changed");
    assert_eq!(sig.params.len(), 2);
}

#[test]
fn test_parse_if_elif_else() {
    let source = "func f():\n    if a:\n        pass\n    elif b:\n        pass\n    else:\n        pass\n";
    let file = parse_str(source);
    let func = file.items[0].as_func().unwrap();
    let stmt = &func.body[0];
    let if_stmt = match &stmt.kind {
        StmtKind::If(s) => s,
        _ => panic!("expected If"),
    };
    assert_eq!(if_stmt.elif_branches.len(), 1);
    assert!(if_stmt.else_body.is_some());
}

#[test]
fn test_parse_error_recovery() {
    // Missing colon after func signature — parser should recover and parse the body
    let (tokens, _) = lex("func f()\n    pass\n", PathBuf::from("test.gd"));
    let (file, errors) = parse(&tokens);
    assert!(!errors.is_empty());
    assert!(errors[0].message.contains("expected"));
    // Partial parse still has the function
    assert_eq!(file.items.len(), 1);
}
```
