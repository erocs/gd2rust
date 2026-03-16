# API: Shared Types (`shared`)

Types used across multiple pipeline stages. No stage-specific logic lives here.

---

## `Span`

Source location attached to every token and AST node.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub file: PathBuf,
    pub line: u32,      // 1-based
    pub col: u32,       // 1-based
    pub len: u32,       // byte length of the spanned text
}

impl Span {
    pub fn new(file: PathBuf, line: u32, col: u32, len: u32) -> Self;

    /// A span used in tests where location doesn't matter.
    pub fn dummy() -> Self;

    /// Merge two spans into one covering both (must be same file).
    pub fn merge(a: Span, b: Span) -> Self;
}
```

---

## `Spanned<T>`

A value paired with its source location.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    pub fn new(value: T, span: Span) -> Self;

    /// Wrap a value with a dummy span (for tests).
    pub fn dummy(value: T) -> Self;

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Spanned<U>;
}
```

---

## `DiagnosticLevel`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Note,
}
```

---

## `Diagnostic`

A single compiler message with source location.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub span: Span,
    /// Optional suggestion shown below the message.
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self;
    pub fn warning(message: impl Into<String>, span: Span) -> Self;
    pub fn note(message: impl Into<String>, span: Span) -> Self;

    pub fn with_hint(self, hint: impl Into<String>) -> Self;

    pub fn is_error(&self) -> bool;
    pub fn is_warning(&self) -> bool;
}
```

---

## `DiagnosticBag`

Accumulates diagnostics from one or more pipeline stages.

```rust
#[derive(Debug, Default)]
pub struct DiagnosticBag {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticBag {
    pub fn new() -> Self;

    pub fn push(&mut self, diag: Diagnostic);

    pub fn extend(&mut self, diags: impl IntoIterator<Item = Diagnostic>);

    pub fn has_errors(&self) -> bool;

    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic>;

    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic>;

    /// Consume and return all diagnostics.
    pub fn into_vec(self) -> Vec<Diagnostic>;

    /// Number of diagnostics at Error level.
    pub fn error_count(&self) -> usize;
}
```

### Ordering guarantees

All three retrieval methods preserve **insertion order**:

- `errors()` — iterates `Error`-level diagnostics in the order they were pushed,
  skipping `Warning` and `Note` entries.
- `warnings()` — iterates `Warning`-level diagnostics in the order they were pushed,
  skipping `Error` and `Note` entries.
- `into_vec()` — returns all diagnostics (all levels) in the exact order they were
  pushed via `push` / `extend`.

Interleaving example: if you push `Error A`, `Warning B`, `Error C` in that order,
then `errors()` yields `[A, C]`, `warnings()` yields `[B]`, and `into_vec()` yields
`[A, B, C]`.

---

## `InferredType`

Backend-agnostic representation of a resolved type. The Type Inferrer fills AST nodes
with this enum. Backends translate it to a concrete type name via `TypeMap`.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InferredType {
    // Primitives
    Int,            // GDScript int
    Float,          // GDScript float
    Bool,
    GdString,       // GDScript String
    StringName,
    NodePath,

    // Math / geometry
    Vector2,
    Vector2i,
    Vector3,
    Vector3i,
    Vector4,
    Color,
    Rect2,
    Rect2i,
    Transform2D,
    Transform3D,
    Basis,
    Quaternion,
    Plane,
    Aabb,

    // Collections
    TypedArray(Box<InferredType>),  // Array[T]
    UntypedArray,                   // Array (no type parameter)
    Dictionary,
    PackedByteArray,
    PackedInt32Array,
    PackedInt64Array,
    PackedFloat32Array,
    PackedFloat64Array,
    PackedStringArray,
    PackedVector2Array,
    PackedVector3Array,
    PackedColorArray,

    // Other built-ins
    Callable,
    Signal,
    Variant,        // fallback / explicit dynamic

    // Object types
    Class(String),              // any Godot or user-defined class
    Optional(Box<InferredType>), // nullable reference (Option<Gd<T>> in Rust)

    // Function return only
    Void,
}

impl InferredType {
    /// True if the type is a Godot object reference (Class or Optional<Class>).
    pub fn is_object(&self) -> bool;

    /// True if the type is a primitive (not heap-allocated).
    pub fn is_primitive(&self) -> bool;

    /// Unwrap Optional, returning the inner type.
    pub fn unwrap_optional(&self) -> Option<&InferredType>;

    /// Return the class name if this is Class(name) or Optional(Class(name)).
    pub fn class_name(&self) -> Option<&str>;
}
```

---

## `TypeEnv`

The read-only type environment returned by `infer()` and consumed by the Code Generator.
It exposes only query methods — mutation is the inferrer's internal concern.

```rust
#[derive(Debug)]
pub struct TypeEnv { /* private */ }

impl TypeEnv {
    /// Look up a name that may be a local, parameter, or field.
    /// Returns None if not found.
    pub fn lookup(&self, name: &str) -> Option<&InferredType>;

    /// Look up only class-level fields (excludes function-local variables).
    pub fn lookup_field(&self, name: &str) -> Option<&InferredType>;

    /// Look up a function's return type by name.
    pub fn lookup_return_type(&self, name: &str) -> Option<&InferredType>;

    /// Look up a function's parameter types by name.
    pub fn lookup_params(&self, name: &str) -> Option<&[InferredType]>;
}
```

### `TypeEnvBuilder` (internal, `pub(crate)`)

Used exclusively by the type inferrer to construct a `TypeEnv`. Not accessible to
backends or tests outside the `type_inferrer` crate.

```rust
pub(crate) struct TypeEnvBuilder { /* private */ }

impl TypeEnvBuilder {
    pub(crate) fn new() -> Self;

    pub(crate) fn insert_local(&mut self, name: String, ty: InferredType);
    pub(crate) fn insert_field(&mut self, name: String, ty: InferredType);
    pub(crate) fn insert_func(
        &mut self,
        name: String,
        params: Vec<InferredType>,
        return_ty: InferredType,
    );

    /// Open a new lexical scope. Variables declared inside shadow outer ones.
    pub(crate) fn push_scope(&mut self);

    /// Close the innermost scope, discarding its locals.
    ///
    /// # Panics
    /// Panics if called when no scope has been pushed (i.e. the scope stack is empty).
    /// Every `push_scope` must be matched by exactly one `pop_scope`.
    pub(crate) fn pop_scope(&mut self);

    /// Freeze the builder into a read-only TypeEnv for handing off to the backend.
    pub(crate) fn build(self) -> TypeEnv;
}
```

---

## Test Helpers

These utilities live in `shared::test_utils` and are only compiled under `#[cfg(test)]`.

```rust
/// Build a Span pointing at line 1, col 1 of a fake file.
pub fn span(line: u32, col: u32) -> Span;

/// Build a Diagnostic::Error with a dummy span.
pub fn err(msg: &str) -> Diagnostic;

/// Assert a DiagnosticBag has exactly n errors.
pub fn assert_error_count(bag: &DiagnosticBag, n: usize);

/// Assert a DiagnosticBag contains a message matching the given substring.
pub fn assert_has_error(bag: &DiagnosticBag, substr: &str);
```
