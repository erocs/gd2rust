# API: Type Inferrer (`type_inferrer`)

Annotates a parsed `ast::File` with `InferredType` values on every node that carries one,
and populates `is_virtual` / `virtual_trait` on every `Func`. Returns a `TypeEnv`
summarising the file's declared types for use by the Code Generator.

---

## `TypeError`

Distinct from a `Diagnostic` — these are the typed error values the inferrer produces
before converting to diagnostics.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    /// A name was used but could not be found in TypeEnv or ClassRegistry.
    UnknownName {
        name: String,
        span: Span,
    },
    /// A field or method was accessed on a type that doesn't have it.
    UnknownMember {
        ty: InferredType,
        member: String,
        span: Span,
    },
    /// A function was called with the wrong number of arguments.
    ArityMismatch {
        func_name: String,
        expected: usize,
        found: usize,
        span: Span,
    },
    /// A type annotation is present but refers to an unknown class.
    UnknownType {
        name: String,
        span: Span,
    },
    /// A cycle was detected in type inference (e.g. mutually recursive functions
    /// with no annotations).
    InferenceCycle {
        names: Vec<String>,
        span: Span,
    },
}

impl TypeError {
    pub fn into_diagnostic(self) -> Diagnostic;
    pub fn span(&self) -> &Span;
}
```

---

## `InferResult`

Return type of `infer()`.

```rust
pub struct InferResult {
    /// The AST with all inferred_* fields populated.
    pub file: ast::File,
    /// File-local type environment for use by the Code Generator.
    pub type_env: TypeEnv,
    /// Errors and warnings from inference. Errors mean at least one type
    /// could not be resolved; warnings indicate Variant fallbacks.
    pub diagnostics: Vec<Diagnostic>,
}
```

---

## `infer()`

```rust
/// Annotate a parsed AST with inferred types.
///
/// `file`     — output of `parse()`; all inferred_* fields are None on input
/// `registry` — ClassRegistry built by the pre-pass; read-only
///
/// Returns an InferResult. If `result.diagnostics` contains any Error-level
/// entries the generated code may not compile, but the file is still returned
/// to allow the pipeline to report all errors at once.
pub fn infer(file: ast::File, registry: &ClassRegistry) -> InferResult;
```

### Contract

- Every `ClassVar`, `Const`, `Param`, `VarDecl`, and `Expr` node in the returned `file`
  has `inferred_type` set to `Some(_)` — never left `None`
- Every `Func` node has `inferred_return_type` set to `Some(_)`
- Every `Func` node has `is_virtual` and `virtual_trait` set; these are `false`/`None`
  for methods not found in the ClassRegistry inheritance chain
- Every `Func` node has `is_coroutine` set; `true` if any `Await` expression appears
  anywhere in the function body (set by the parser, validated here — see `ast.md`)
- When `if`/`match` branches produce incompatible types, the result is widened to
  `InferredType::Variant` and a `Warning`-level diagnostic is emitted — this is never
  a hard error, matching GDScript's own behaviour
- Unresolvable types are set to `InferredType::Variant`; a `Warning`-level diagnostic
  is emitted for each one
- Unresolvable `extends` targets produce an `Error`-level diagnostic; the class's base
  is set to `InferredType::Class("Object")`
- `infer()` never panics

---

## Example Usage in Tests

```rust
fn infer_str(source: &str) -> InferResult {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    infer(file, &registry)
}

#[test]
fn test_infer_int_literal() {
    let result = infer_str("var x = 42\n");
    let var = result.file.items[0].as_class_var().unwrap();
    assert_eq!(var.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_infer_float_literal() {
    let result = infer_str("var x := 3.14\n");
    let var = result.file.items[0].as_class_var().unwrap();
    assert_eq!(var.inferred_type, Some(InferredType::Float));
}

#[test]
fn test_infer_typed_annotation() {
    let result = infer_str("var health: int = 100\n");
    let var = result.file.items[0].as_class_var().unwrap();
    assert_eq!(var.inferred_type, Some(InferredType::Int));
    assert!(result.diagnostics.iter().all(|d| !d.is_error()));
}

#[test]
fn test_infer_typed_array() {
    let result = infer_str("var items: Array[int]\n");
    let var = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        var.inferred_type,
        Some(InferredType::TypedArray(Box::new(InferredType::Int)))
    );
}

#[test]
fn test_infer_virtual_method_flagged() {
    let result = infer_str("extends Node2D\nfunc _ready():\n    pass\n");
    let func = result.file.items[0].as_func().unwrap();
    assert!(func.is_virtual);
    assert_eq!(func.virtual_trait.as_deref(), Some("INode2D"));
}

#[test]
fn test_infer_non_virtual_method_not_flagged() {
    let result = infer_str("extends Node2D\nfunc my_helper():\n    pass\n");
    let func = result.file.items[0].as_func().unwrap();
    assert!(!func.is_virtual);
    assert!(func.virtual_trait.is_none());
}

#[test]
fn test_infer_unknown_type_falls_back_to_variant() {
    let result = infer_str("var x: SomeUnknownClass\n");
    let var = result.file.items[0].as_class_var().unwrap();
    assert_eq!(var.inferred_type, Some(InferredType::Variant));
    assert!(result.diagnostics.iter().any(|d| d.is_warning()));
}

#[test]
fn test_infer_unknown_type_emits_warning_not_error() {
    let result = infer_str("var x: SomeUnknownClass\n");
    assert!(!result.diagnostics.iter().any(|d| d.is_error()));
    assert!(result.diagnostics.iter().any(|d| d.is_warning()));
}
```
