//! Shared types used across all pipeline stages.
//!
//! See `docs/api/shared-types.md` for the full API specification.
//!
//! # Types
//!
//! ## Source locations
//! - [`Span`] — `{ file, line, col, len }`; carried by every token and AST node
//! - [`Spanned<T>`] — a value paired with its source location; used for lightweight
//!   values that are not full AST nodes (identifiers, keyword positions, etc.)
//!
//! ## Diagnostics
//! - [`DiagnosticLevel`] — `Error | Warning | Note`
//! - [`Diagnostic`] — a single compiler message: level + message + span + optional hint
//! - [`DiagnosticBag`] — accumulates diagnostics from one or more stages;
//!   `has_errors()` drives the pipeline gate before `emit()`
//!
//! ## Type system
//! - [`InferredType`] — backend-agnostic resolved type filled onto AST nodes by the
//!   Type Inferrer. Backends translate this to a concrete type string via `TypeMap`.
//!   Includes primitives (`Int`, `Float`, `Bool`), math types (`Vector2`, `Color`, `Projection`, …),
//!   collections (`TypedArray(T)`, `Dictionary`, `PackedByteArray`, …),
//!   object types (`Class(String)`, `Optional(Box<InferredType>)`),
//!   resource IDs (`Rid`), enum/bitfield types (`Enum { class, name }`, `Bitfield { class, name }`),
//!   and `Void`/`Variant`.
//! - [`TypeEnv`] — read-only type environment returned by `infer()` and consumed by
//!   the Code Generator; exposes `lookup`, `lookup_field(name)`, `lookup_return_type`,
//!   `lookup_params`
//! - `TypeEnvBuilder` — `pub(crate)` builder used exclusively by `type_inferrer`;
//!   supports `push_scope`/`pop_scope` for lexical scoping; `.build()` freezes into `TypeEnv`
//!
//! # Test helpers (`shared::test_utils`, `#[cfg(test)]` only)
//! - `span(line, col)` — build a `Span` at the given position in a fake file
//! - `err(msg)` — build a `Diagnostic::Error` with a dummy span
//! - `assert_error_count(bag, n)` — assert exactly n errors
//! - `assert_has_error(bag, substr)` — assert at least one error message contains `substr`

use std::collections::HashMap;
use std::path::PathBuf;

#[cfg(test)]
pub mod test_utils;

#[cfg(test)]
mod tests;

// ── Span ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub file: PathBuf,
    pub line: u32,
    pub col: u32,
    pub len: u32,
}

impl Span {
    pub fn new(file: PathBuf, line: u32, col: u32, len: u32) -> Self {
        Span { file, line, col, len }
    }

    pub fn dummy() -> Self {
        Span::new(PathBuf::from("<dummy>"), 1, 1, 0)
    }

    pub fn merge(a: Span, b: Span) -> Self {
        assert_eq!(a.file, b.file, "Span::merge: cannot merge spans from different files");
        let len = if a.line == b.line {
            b.col + b.len - a.col
        } else {
            a.len
        };
        Span { file: a.file, line: a.line, col: a.col, len }
    }
}

// ── Spanned<T> ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    pub fn new(value: T, span: Span) -> Self {
        Spanned { value, span }
    }

    pub fn dummy(value: T) -> Self {
        Spanned { value, span: Span::dummy() }
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Spanned<U> {
        Spanned { value: f(self.value), span: self.span }
    }
}

// ── DiagnosticLevel ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Note,
}

// ── Diagnostic ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub span: Span,
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Diagnostic { level: DiagnosticLevel::Error, message: message.into(), span, hint: None }
    }

    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Diagnostic { level: DiagnosticLevel::Warning, message: message.into(), span, hint: None }
    }

    pub fn note(message: impl Into<String>, span: Span) -> Self {
        Diagnostic { level: DiagnosticLevel::Note, message: message.into(), span, hint: None }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn is_error(&self) -> bool {
        self.level == DiagnosticLevel::Error
    }

    pub fn is_warning(&self) -> bool {
        self.level == DiagnosticLevel::Warning
    }
}

// ── DiagnosticBag ─────────────────────────────────────────────────────────────

#[derive(Debug, Default)]
pub struct DiagnosticBag {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticBag {
    pub fn new() -> Self {
        DiagnosticBag::default()
    }

    pub fn push(&mut self, diag: Diagnostic) {
        self.diagnostics.push(diag);
    }

    pub fn extend(&mut self, diags: impl IntoIterator<Item = Diagnostic>) {
        self.diagnostics.extend(diags);
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_error())
    }

    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|d| d.is_error())
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|d| d.is_warning())
    }

    pub fn into_vec(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.is_error()).count()
    }
}

// ── InferredType ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InferredType {
    // Primitives
    Int,
    Float,
    Bool,
    GdString,
    StringName,
    NodePath,

    // Math / geometry
    Vector2,
    Vector2i,
    Vector3,
    Vector3i,
    Vector4,
    Vector4i,
    Color,
    Rect2,
    Rect2i,
    Transform2D,
    Transform3D,
    Basis,
    Quaternion,
    Plane,
    Aabb,
    Projection,

    // Collections
    TypedArray(Box<InferredType>),
    UntypedArray,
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
    Rid,
    Callable,
    Signal,
    Variant,

    // Enum / bitfield types from extension_api.json
    Enum     { class: Option<String>, name: String },
    Bitfield { class: Option<String>, name: String },

    // User-defined enum (declared in GDScript with `enum`)
    UserEnum { name: String },

    // Object types
    Class(String),
    Optional(Box<InferredType>),

    // Function return only
    Void,
}

impl InferredType {
    pub fn is_object(&self) -> bool {
        match self {
            InferredType::Class(_) => true,
            InferredType::Optional(inner) => matches!(inner.as_ref(), InferredType::Class(_)),
            _ => false,
        }
    }

    pub fn is_primitive(&self) -> bool {
        matches!(self,
            InferredType::Int
            | InferredType::Float
            | InferredType::Bool
            | InferredType::GdString
            | InferredType::StringName
            | InferredType::NodePath
            | InferredType::Vector2
            | InferredType::Vector2i
            | InferredType::Vector3
            | InferredType::Vector3i
            | InferredType::Vector4
            | InferredType::Vector4i
            | InferredType::Color
            | InferredType::Rect2
            | InferredType::Rect2i
            | InferredType::Transform2D
            | InferredType::Transform3D
            | InferredType::Basis
            | InferredType::Quaternion
            | InferredType::Plane
            | InferredType::Aabb
            | InferredType::Projection
        )
    }

    pub fn unwrap_optional(&self) -> Option<&InferredType> {
        match self {
            InferredType::Optional(inner) => Some(inner.as_ref()),
            _ => None,
        }
    }

    pub fn class_name(&self) -> Option<&str> {
        match self {
            InferredType::Class(name) => Some(name.as_str()),
            InferredType::Optional(inner) => {
                if let InferredType::Class(name) = inner.as_ref() {
                    Some(name.as_str())
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn enum_name(&self) -> Option<&str> {
        match self {
            InferredType::Enum { name, .. } | InferredType::Bitfield { name, .. } => Some(name.as_str()),
            _ => None,
        }
    }
}

// ── TypeEnv ───────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct TypeEnv {
    fields: HashMap<String, InferredType>,
    locals: HashMap<String, InferredType>,
    funcs: HashMap<String, (Vec<InferredType>, InferredType)>,
}

impl TypeEnv {
    pub fn lookup(&self, name: &str) -> Option<&InferredType> {
        self.locals.get(name).or_else(|| self.fields.get(name))
    }

    pub fn lookup_field(&self, name: &str) -> Option<&InferredType> {
        self.fields.get(name)
    }

    pub fn lookup_return_type(&self, name: &str) -> Option<&InferredType> {
        self.funcs.get(name).map(|(_, ret)| ret)
    }

    pub fn lookup_params(&self, name: &str) -> Option<&[InferredType]> {
        self.funcs.get(name).map(|(params, _)| params.as_slice())
    }
}

// ── TypeEnvBuilder ────────────────────────────────────────────────────────────

pub(crate) struct TypeEnvBuilder {
    fields: HashMap<String, InferredType>,
    base_locals: HashMap<String, InferredType>,
    scope_stack: Vec<HashMap<String, InferredType>>,
    funcs: HashMap<String, (Vec<InferredType>, InferredType)>,
}

impl TypeEnvBuilder {
    pub(crate) fn new() -> Self {
        TypeEnvBuilder {
            fields: HashMap::new(),
            base_locals: HashMap::new(),
            scope_stack: Vec::new(),
            funcs: HashMap::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn push_scope(&mut self) {
        self.scope_stack.push(HashMap::new());
    }

    #[cfg(test)]
    pub(crate) fn pop_scope(&mut self) {
        assert!(
            !self.scope_stack.is_empty(),
            "TypeEnvBuilder::pop_scope called with no matching push_scope"
        );
        self.scope_stack.pop();
    }

    pub(crate) fn insert_local(&mut self, name: String, ty: InferredType) {
        if let Some(top) = self.scope_stack.last_mut() {
            top.insert(name, ty);
        } else {
            self.base_locals.insert(name, ty);
        }
    }

    pub(crate) fn insert_field(&mut self, name: String, ty: InferredType) {
        self.fields.insert(name, ty);
    }

    pub(crate) fn insert_func(
        &mut self,
        name: String,
        params: Vec<InferredType>,
        return_ty: InferredType,
    ) {
        self.funcs.insert(name, (params, return_ty));
    }

    pub(crate) fn build(self) -> TypeEnv {
        let mut locals = self.base_locals;
        for scope in self.scope_stack {
            locals.extend(scope);
        }
        TypeEnv {
            fields: self.fields,
            locals,
            funcs: self.funcs,
        }
    }
}
