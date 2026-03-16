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
  **Scope boundary:** an `await` inside a nested `func` definition (lambda or
  inner-class method) does **not** set `is_coroutine` on the enclosing function —
  each `Func` node tracks only awaits that belong to its own body, not to any
  nested `Func` node within it.

  ```gdscript
  func outer():
      var fn = func():
          await signal_timeout  # sets is_coroutine on the lambda, NOT on outer
      fn.call()
  # outer.is_coroutine == false
  # lambda Func node: is_coroutine == true
  ```

### Error Recovery

The parser always returns a valid `ast::File`. When syntax errors are encountered
it applies best-effort recovery so that as many items as possible are still parsed.

**Guarantees:**

- The returned `ast::File` is never `None` and never causes a panic.
- Recovery is triggered at the item boundary (top-level) and at the statement
  boundary (inside function bodies). The parser skips tokens until it reaches
  a synchronisation point, then resumes parsing.
- Synchronisation points are: `Newline` at the top level; `Newline` or `Dedent`
  inside a function body.
- Constructs that trigger recovery: missing `:` after `func`/`if`/`for`/`while`,
  unmatched `(` / `[` / `{`, and any unexpected token at the start of a statement.
- Items parsed before the first error are always present in `ast::File.items`.
  Items after a recovery point may be missing if the parser could not re-sync.
- Each `ParseError` in the returned `Vec` corresponds to one recovery event;
  the `expected` field lists what the parser needed, `found` what it saw.

---

## AST Grammar Summary

The parser produces an `ast::File`. Full type definitions are in
[`docs/api/ast.md`](ast.md). The tree structure is summarised below for quick
reference when reading or writing tests.

```
File
└── items: Vec<Item>
    ├── ClassVar  { name, type_hint?, default_value?, annotations, inferred_type }
    ├── Func      { name, params: Vec<Param>, return_type?, body: Vec<Stmt>,
    │               is_static, is_coroutine, is_virtual, virtual_trait,
    │               inferred_return_type }
    ├── Signal    { name, params: Vec<Param> }
    ├── GdEnum    { name, variants: Vec<EnumVariant { name, explicit_value? }> }
    ├── Const     { name, type_hint?, value: Expr, inferred_type }
    └── InnerClass{ name, extends?, items: Vec<Item> }

Param { name, type_hint?, default_value?, inferred_type }

TypeExpr
├── Named(Spanned<String>)                          // int, Node2D
└── Parameterized(Spanned<String>, Vec<TypeExpr>)   // Array[int], Dictionary[String, int]

StmtKind
├── If       { condition, then_body, elif_branches, else_body? }
├── For      { variable, type_hint?, iterable, body }
├── While    { condition, body }
├── Match    { value, arms: Vec<MatchArm { pattern, guard?, body }> }
├── Return(Expr?)
├── Assign       { target, value }
├── AugAssign    { target, op, value }  (op: Add|Sub|Mul|Div|Mod|BitAnd|BitOr|BitXor|Shl|Shr)
├── VarDecl  { name, type_hint?, initializer?, is_inferred }
├── ExprStmt(Expr)
├── Pass | Break | Continue

MatchPattern
├── Wildcard                        // _
├── Literal(Expr)                   // 1, "foo", true
├── Binding { name, inferred_type } // var x
├── EnumVariant { enum_name, variant }  // MyEnum.VALUE
├── Array(Vec<MatchPattern>)            // [a, b, _]
├── Rest                                // .. (rest/spread inside Array)
└── Alternative(Vec<MatchPattern>)      // 1, 2, 3

ExprKind
├── IntLit(i64) | FloatLit(f64) | StringLit(String) | BoolLit(bool) | Null
├── Name(String) | SelfExpr | SuperExpr
├── Attribute(Expr, Spanned<String>)
├── Subscript(Expr, Expr)
├── Call         { callee, args: Vec<Expr>, kwargs: Vec<(String, Expr)> }
├── BinOp(Expr, BinOp, Expr)    // see Operator Precedence table
├── UnaryOp(UnaryOp, Expr)      // UnaryOp: Neg | Not | BitNot
├── Await(Expr)
├── Ternary      { condition, then_expr, else_expr }
├── Lambda       { params, body: Vec<Stmt>, is_coroutine }
├── Array(Vec<Expr>) | Dict(Vec<(Expr, Expr)>)
├── GetNode(Spanned<String>)    // $NodePath
└── UniqueNode(Spanned<String>) // %UniqueName
```

> All `inferred_*` fields are `None` after parsing. They are filled by the
> Type Inferrer.

---

## Operator Precedence

The table below defines how the parser resolves ambiguity in expressions.
Level 1 binds most tightly (highest precedence); level 22 binds least tightly (lowest).

| Level | Operator(s) | Description | Associativity |
|-------|-------------|-------------|---------------|
| 1 | literals, `Ident`, `SelfKw`, `Super`, `$Ident`, `%Ident` | Primary expressions | — |
| 2 | `x[i]` | Subscript | left |
| 3 | `x.attr` | Attribute access | left |
| 4 | `x(args)` | Function/method call | left |
| 5 | `await x` | Await expression | prefix |
| 6 | `x is T`, `x is not T` (`Is`, `Is`+`Not`) | Type check | left |
| 7 | `x ** y` (`StarStar`) | Exponentiation | **left** |
| 8 | `~x` (`Tilde`) | Bitwise NOT | prefix |
| 9 | `+x`, `-x` (`Plus`, `Minus`) | Identity / Negation | prefix |
| 10 | `*`, `/`, `%` (`Star`, `Slash`, `Percent`) | Multiplicative | left |
| 11 | `+`, `-` (`Plus`, `Minus`) | Additive | left |
| 12 | `<<`, `>>` (`LtLt`, `GtGt`) | Bit shift | left |
| 13 | `&` (`Amp`) | Bitwise AND | left |
| 14 | `^` (`Caret`) | Bitwise XOR | left |
| 15 | `\|` (`Pipe`) | Bitwise OR | left |
| 16 | `==`, `!=`, `<`, `>`, `<=`, `>=` | Comparison, **non-chaining** | left |
| 17 | `in`, `not in` (`In`, `Not`+`In`) | Inclusion checking | left |
| 18 | `not x`, `!x` (`Not`) | Logical NOT | prefix |
| 19 | `and`, `&&` (`And`) | Logical AND | left |
| 20 | `or`, `\|\|` (`Or`) | Logical OR | left |
| 21 | `x if c else y` | Ternary conditional | right |
| 22 | `x as T` (`As`) | Type cast | left |

### Notes

- **`**` is left-associative**: `2 ** 2 ** 3` parses as `(2 ** 2) ** 3` = 64.
- **`**` has higher precedence than unary `-`/`+`/`~`**: so `-a ** 2` parses as
  `-(a ** 2)`, not `(-a) ** 2`.
- **Comparison operators do not chain**: `a < b < c` is a parse error. Use
  `a < b and b < c` instead.
- **`not in`** is two tokens (`Not`, `In`) that the parser joins into a single binary
  operator. Similarly **`is not`** (`Is`, `Not`) is a single negated type-check operator.
- **`$Ident`** (`Dollar` + `Ident`) produces `ExprKind::GetNode`. **`%Ident`** (`Percent`
  + `Ident`) at expression-start produces `ExprKind::UniqueNode`. `Percent` in an infix
  position remains the modulo operator. Disambiguation is purely positional.
- **`as`** is a type-cast expression, not a statement. Its right operand must be a type
  name (`Ident`), not a general expression.
- **Assignment** (`=`, `+=`, `-=`, …) is a **statement**, not an expression, and does not
  appear in this table.
- **Ternary** right-associativity means `a if c1 else b if c2 else d` parses as
  `a if c1 else (b if c2 else d)`.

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
