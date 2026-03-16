# gd2rust — Testing Strategy

Every phase of development ships with tests for its new pipeline stage. Tests are written
before or alongside the implementation, not after. This document defines the test types,
directory layout, and policies.

---

## Test Types

### 1. Unit Tests (per pipeline stage)

Each pipeline stage (`lexer`, `parser`, `type_inferrer`, `codegen`) has inline unit tests
in `src/` and/or a `tests/` module within the crate. These tests exercise the stage in
isolation with minimal dependencies.

#### Lexer tests

Assert that a GDScript snippet produces the exact expected token stream:

```rust
#[test]
fn test_indent_dedent() {
    let tokens = lex("if true:\n    pass\n").unwrap();
    assert_eq!(tokens, vec![
        Token::If, Token::True, Token::Colon, Token::Newline,
        Token::Indent,
        Token::Pass, Token::Newline,
        Token::Dedent,
        Token::Eof,
    ]);
}
```

#### Parser tests

Assert AST shape using pattern matching or a helper `assert_ast_eq!` macro:

```rust
#[test]
fn test_func_with_return() {
    let ast = parse("func add(a: int, b: int) -> int:\n    return a + b\n").unwrap();
    let func = ast.items[0].as_func().unwrap();
    assert_eq!(func.name, "add");
    assert_eq!(func.params.len(), 2);
    assert!(matches!(func.return_type, Some(TypeExpr::Named(ref s)) if s == "int"));
}
```

#### Type inferrer tests

Assert that each node in the typed AST has the expected `InferredType`:

```rust
#[test]
fn test_infer_float_literal() {
    let typed = infer("var x := 3.14\n").unwrap();
    let var_decl = typed.items[0].as_var().unwrap();
    assert_eq!(var_decl.inferred_type, Some(InferredType::F64));
}
```

#### Code generator tests

Assert that the emitted string matches expected Rust snippets (not full files — just the
relevant function or struct block):

```rust
#[test]
fn test_emit_export_field() {
    let rust = codegen_field(&ClassVar {
        name: "speed".into(),
        annotations: vec![Annotation::Export],
        inferred_type: Some(InferredType::F64),
        default: Some(Expr::FloatLit(200.0)),
    });
    assert!(rust.contains("#[export]"));
    assert!(rust.contains("speed: f64"));
}
```

---

### 2. Snapshot / Golden File Tests

For each GDScript fixture, the transpiler's full output (Rust source) is compared against
a checked-in `.rs` snapshot. On mismatch, the test fails and prints a diff.

#### Layout

```
tests/
├── fixtures/
│   ├── basic_class.gd
│   ├── basic_class.rs          # expected output (snapshot)
│   ├── exports.gd
│   ├── exports.rs
│   ├── signals.gd
│   ├── signals.rs
│   ├── coroutines.gd
│   ├── coroutines.rs
│   └── ...
└── snapshot_tests.rs
```

#### Update workflow

```sh
# regenerate all snapshots (review diffs with git diff before committing)
cargo test --test snapshot_tests -- --update-snapshots
```

#### Coverage targets per phase

| Phase | New fixtures |
|-------|-------------|
| 1 | `basic_class.gd`, `typed_vars.gd`, `funcs.gd` |
| 2 | `exports.gd`, `control_flow.gd`, `const_and_static.gd` |
| 3 | `signals.gd`, `virtual_methods.gd`, `onready.gd`, `tool.gd`, `match.gd` |
| 4 | `await_timer.gd`, `await_signal.gd`, `coroutine_loop.gd` |
| 5 | `builtins.gd`, `input.gd`, `array_ops.gd`, `dict_ops.gd`, `lambdas.gd` |

---

### 3. GDScript Fixtures

`tests/fixtures/` contains representative `.gd` files — one per language feature. Each
fixture is intentionally minimal (it exercises one feature, not a whole game). Guidelines:

- Keep fixtures under 50 lines
- Include a header comment describing what the fixture tests:
  ```gdscript
  # fixture: signals — basic signal definition and emission
  ```
- Fixtures are the source of truth for both snapshot tests and compile tests

---

### 4. Compile Tests

Generated Rust code must pass `cargo check`. CI runs these after snapshot tests:

```sh
# for each .rs snapshot, copy into a temp Cargo project and cargo check
cargo test --test compile_tests
```

The compile test harness:

1. Creates a temporary directory with a minimal `Cargo.toml` that depends on `gdext`
2. Writes the snapshot `.rs` as `src/lib.rs`
3. Runs `cargo check` — failure means the generated code does not compile
4. Cleans up the temp directory

Full `cargo build` (linking) is optional in local dev but runs in the weekly CI job to
catch linker-level issues.

---

### 5. Round-Trip Integration Tests

**Phase 5+.** Load the generated DLL into a headless Godot process and assert that the
class behaves identically to the original GDScript.

#### Setup

```
tests/integration/
├── project/                    # minimal Godot 4 project
│   ├── project.godot
│   ├── run_tests.gd            # GDScript test runner (prints PASS/FAIL)
│   └── scenes/
│       └── test_scene.tscn
└── run_integration.sh          # builds DLL, launches Godot headless, checks exit code
```

#### How it works

1. `run_integration.sh` runs `gd2rust` on each fixture, producing a Rust crate
2. `cargo build --release` compiles the DLL
3. The DLL is copied into `tests/integration/project/`
4. `godot --headless --path tests/integration/project/` runs `run_tests.gd`
5. The script exits 0 on all-pass, non-zero on any failure
6. CI captures the exit code

#### Limitations

- Requires a Godot 4 binary in `PATH` (CI installs it from the official release)
- Only feasible for deterministic behavior (not physics, not rendering)
- Not run on every commit — runs nightly or on release branches

---

### 6. Negative / Error Tests

Feed invalid or unsupported GDScript to the transpiler and assert:

- The process exits with a non-zero code
- The diagnostic output contains a human-readable message including the offending line/col
- The process does **not** panic (no `unwrap` or `panic!` in diagnostic paths)

```rust
#[test]
fn test_undefined_type_error() {
    let result = transpile("var x: NonExistentType = 0\n");
    assert!(result.is_err());
    let diag = result.unwrap_err();
    assert!(diag.message.contains("NonExistentType"));
    assert!(diag.span.line == 1);
}
```

Negative fixture naming convention: `tests/fixtures/errors/missing_type.gd`,
`tests/fixtures/errors/recursive_coroutine.gd`, etc.

---

### 7. Type Inference Tests

Assert that the type inferrer produces the correct `InferredType` for each fixture node.
These are distinct from unit tests in that they run the full inferrer against a fixture
file:

```rust
#[test]
fn test_infer_array_typed() {
    let typed = infer_file("tests/fixtures/typed_array.gd").unwrap();
    let field = find_field(&typed, "items");
    assert_eq!(field.inferred_type, Some(InferredType::TypedArray(Box::new(InferredType::I64))));
}
```

---

## CI Pipeline

```yaml
# runs on every PR and push to main
jobs:
  test:
    steps:
      - cargo test               # all unit + snapshot tests
      - cargo test --test compile_tests   # compile checks
  nightly:
    steps:
      - cargo test               # all unit + snapshot tests
      - cargo test --test compile_tests
      - bash tests/integration/run_integration.sh   # full round-trip
```

---

## Coverage Policy

- Each phase's new pipeline stage must have **unit test coverage before merging**
- Snapshot tests must be updated (not deleted) when output changes — reviewers see the diff
- No phase is considered complete until its compile tests pass in CI
- `cargo test` must pass with zero failures on `main` at all times

---

## Test Naming Conventions

| What | Convention | Example |
|------|-----------|---------|
| Lexer unit test | `test_lex_<construct>` | `test_lex_annotation` |
| Parser unit test | `test_parse_<construct>` | `test_parse_for_loop` |
| Type inferrer unit | `test_infer_<construct>` | `test_infer_nullable_gd` |
| Codegen unit | `test_emit_<construct>` | `test_emit_signal_decl` |
| Snapshot test | `snapshot_<fixture_name>` | `snapshot_basic_class` |
| Compile test | `compile_<fixture_name>` | `compile_exports` |
| Error test | `error_<condition>` | `error_undefined_type` |
