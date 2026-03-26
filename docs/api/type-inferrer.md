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
/// Convenience wrapper — equivalent to infer_with_scene_map(file, registry, None).
///
/// `file`     — output of `parse()`; all inferred_* fields are None on input
/// `registry` — ClassRegistry built by the pre-pass; read-only
///
/// Returns an InferResult. If `result.diagnostics` contains any Error-level
/// entries the generated code may not compile, but the file is still returned
/// to allow the pipeline to report all errors at once.
pub fn infer(file: ast::File, registry: &ClassRegistry) -> InferResult;

/// Full entry point when scene data is available.
///
/// `scene_map` — optional SceneMap built from the .tscn file that owns this
///               script; used to resolve $Path, %Name, and get_node(^"path")
///               expressions to their exact Godot class name.
///               Pass None when no .tscn is present; the inferrer falls back
///               to the last-segment heuristic and then Class("Node").
pub fn infer_with_scene_map(
    file: ast::File,
    registry: &ClassRegistry,
    scene_map: Option<&SceneMap>,
) -> InferResult;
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

## Inference Rules

### Literal Expressions

| `ExprKind` variant | Inferred type |
|---|---|
| `IntLit(_)` | `Int` |
| `FloatLit(_)` | `Float` |
| `BoolLit(_)` | `Bool` |
| `StringLit(_)` | `GdString` |
| `Null` | `Variant` |

---

### Operators

#### `BinOp` — output type by operator category

| Operator category | Operands | Result |
|---|---|---|
| Arithmetic: `Add Sub Mul Div Mod Pow` | `Int` op `Int` | `Int` |
| Arithmetic: `Add Sub Mul Div Mod Pow` | any operand is `Float` | `Float` |
| Arithmetic: `Add Sub` | `GdString` + `GdString` | `GdString` |
| Arithmetic | same vector/color type (e.g. `Vector2 + Vector2`) | that type |
| Arithmetic | incompatible or unknown operand types | `Variant` + `Warning` |
| Comparison: `Eq Ne Lt Gt Le Ge` | any operands | `Bool` |
| Logical: `And Or` | any operands | `Bool` |
| Bitwise: `BitAnd BitOr BitXor Shl Shr` | `Int` op `Int` | `Int` |
| `Is IsNot` | any operands | `Bool` |
| `In NotIn` | any operands | `Bool` |
| `As` | `expr as TypeName` where TypeName starts uppercase | `Class("TypeName")` — user-stated intent preserved |
| `As` | `expr as primitive` (e.g. `as int`, `as float`) | that primitive type |

#### `UnaryOp`

| Operator | Operand type | Result |
|---|---|---|
| `Neg` (`-`) | `Int` | `Int` |
| `Neg` (`-`) | `Float` | `Float` |
| `Neg` (`-`) | other | `Variant` + `Warning` |
| `Not` (`not` / `!`) | any | `Bool` |
| `BitNot` (`~`) | `Int` | `Int` |
| `BitNot` (`~`) | other | `Variant` + `Warning` |

---

### Names and References

| `ExprKind` | Rule |
|---|---|
| `Name(s)` | Look up `s` in `TypeEnv` (current scope then class scope). Found → that type. Not found → `Variant` + `UnknownName` error. |
| `SelfExpr` | `Class(current_class_name)` — from `class_name` declaration or file-path-derived name |
| `SuperExpr` | `Class(extends_class_name)` if the file has `extends`; otherwise `Class("Object")` |

---

### Access Expressions

| `ExprKind` | Rule |
|---|---|
| `Attribute(obj, member)` | Resolve `obj` type, query `ClassRegistry` for the member's type. Found → that type. Unknown member → `Variant` + `UnknownMember` warning. |
| `Subscript(obj, _idx)` | `TypedArray(T)` → `T`; `UntypedArray` → `Variant`; `Dictionary` → `Variant`; `PackedByteArray` → `Int`; `PackedInt32Array`/`PackedInt64Array` → `Int`; `PackedFloat32Array`/`PackedFloat64Array` → `Float`; `PackedStringArray` → `GdString`; `PackedVector2Array` → `Vector2`; `PackedVector3Array` → `Vector3`; `PackedColorArray` → `Color`; other → `Variant` |

---

### Calls

| Callee kind | Rule |
|---|---|
| Local function name in `TypeEnv` | Return type from `TypeEnv.lookup_return_type`. Arity is checked; `ArityMismatch` error on mismatch. |
| Method on a resolved class (via `ClassRegistry`) | Return type from `ClassRegistry`. |
| Unknown name | `Variant` + `UnknownName` error |
| Unknown member on known type | `Variant` + `UnknownMember` error |

---

### Lambda

- A `Lambda` expression always has type `Callable`.
- `is_coroutine` is set syntactically by the parser (true if any `Await` in the body).
- All sub-expressions in the body are inferred (contract: every `Expr` node gets `inferred_type: Some(_)`).

---

### Compound Literals

| `ExprKind` | Inferred type |
|---|---|
| `Array(_)` | `UntypedArray` — GDScript array literals produce an untyped `Array` |
| `Dict(_)` | `Dictionary` |

---

### Ternary

`Ternary { condition, then_expr, else_expr }`:
- `condition`, `then_expr`, and `else_expr` are all inferred.
- `then_expr` and `else_expr` have the same `InferredType` → result is that type.
- They differ → widen to `Variant` + `Warning` diagnostic (branch widening; never a hard error).

---

### `Await`

`Await(expr)` → `Variant`. Signal and coroutine return types are not statically known.

---

### Node Shorthands

Node path expressions resolve their type using the following priority order:

1. **Scene map lookup** — `SceneMap::get_class(path)` (exact, requires `.tscn` data)
2. **Last-segment heuristic** — if the last path segment is a known Godot class name
   (e.g. `$DirectionalLight3D` → `Class("DirectionalLight3D")`)
3. **Fallback** — `Class("Node")`

| `ExprKind` | Inferred type |
|---|---|
| `GetNode(path)` (`$path`) | `Class(T)` via scene map → last-segment registry lookup → `Class("Node")` |
| `UniqueNode(name)` (`%name`) | Same three-step resolution as `GetNode` |
| `Call { callee: Name("get_node"), args: [NodePathLit(p)] }` | Scene map lookup on `p`; if found → `Class(T)`; otherwise falls through to `resolve_method` return type |

> **Without a SceneMap:** `GetNode` and `UniqueNode` return `Class("Node")` unless the
> path's last segment is a known Godot class name.

### `@export` fields of Godot class type

A class variable declared as `@export var foo: SomeGodotClass` is inferred as
`Optional(Class("SomeGodotClass"))` rather than `Class("SomeGodotClass")`. This
reflects gdext's requirement that exported node references be stored as `Option<Gd<T>>`.
Only types identified as Godot built-in classes by `api_map.is_godot_builtin_class()`
receive this wrapping — user-defined class types are inferred as plain `Class(T)`.

---

## Statement Rules

### `VarDecl` (local variable)

Priority order:
1. `type_hint` present → resolve annotation type (same rules as `ClassVar`).
2. `initializer` present (no hint) → infer from the initializer expression.
3. Neither → `Variant`.

The variable name is inserted into the current lexical scope in `TypeEnv`.

### `For` loop

The loop variable's type depends on the iterable's `InferredType`:

| Iterable type | Loop variable type |
|---|---|
| `TypedArray(T)` | `T` |
| `UntypedArray` | `Variant` |
| `Dictionary` | `Variant` (iterates over keys) |
| `GdString` | `GdString` (iterates over characters) |
| Result of a `range(…)` call | `Int` |
| Other / unknown | `Variant` |

The loop variable name is inserted into the body's scope in `TypeEnv`.

### `Assign` / `AugAssign`

- Both the LHS target and the RHS value expressions are fully inferred.
- No hard type-mismatch error is emitted — GDScript is dynamic and allows assignment of any type to any variable.

### `Return`

- The return value expression is inferred.
- If the inferred type matches the function's declared return type → no diagnostic.
- If they differ → no hard error; GDScript allows returning mismatched types dynamically.

### `Match`

- `MatchStmt.value` expression is inferred.
- `Binding` pattern: the bound name is added to the arm's body scope; its `inferred_type` is set to the matched value's type.
- `Literal` pattern: the literal expression is inferred normally.
- `Wildcard`, `Rest`, `EnumVariant`, `Array`, `Alternative`: no new names introduced (except nested `Binding` patterns).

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
