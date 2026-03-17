//! `TypeMap` trait — translates backend-agnostic `InferredType` values into
//! concrete type name strings for the target language.
//!
//! See `docs/api/type-map.md` for the full API specification.
//!
//! Implemented once per backend and injected into the Code Generator.
//! The concrete Rust + gdext implementation lives in `backends/rust_gdext/`.
//!
//! # Trait
//! ```text
//! pub trait TypeMap: Send + Sync {
//!     fn map_type(&self, ty: &InferredType) -> String;   // primary method
//!     fn map_class(&self, class_name: &str) -> String { … }         // default
//!     fn map_optional(&self, inner: &InferredType) -> String { … }  // default
//!     fn map_void(&self) -> Option<String> { … }                    // default
//!     fn map_variant(&self) -> String { … }                         // default
//!     fn map_typed_array(&self, elem: &InferredType) -> String { … } // default
//! }
//! ```
//!
//! ## `map_void()` contract
//! Returns `None` to omit the return type annotation entirely (Rust `fn foo()`), or
//! `Some(s)` to emit `-> s` (e.g. C# returns `Some("void")`).
//! The Code Generator checks this before emitting `->` and skips it on `None`.
//!
//! # `RustGdextTypeMap` mapping table (reference)
//! | `InferredType`        | Output                    |
//! |-----------------------|---------------------------|
//! | `Int`                 | `"i64"`                   |
//! | `Float`               | `"f64"`                   |
//! | `Bool`                | `"bool"`                  |
//! | `GdString`            | `"GString"`               |
//! | `StringName`          | `"StringName"`            |
//! | `NodePath`            | `"NodePath"`              |
//! | `Vector2`/`Vector2i`  | `"Vector2"` / `"Vector2i"` |
//! | `Vector3`/`Vector3i`  | `"Vector3"` / `"Vector3i"` |
//! | `Vector4`             | `"Vector4"`               |
//! | `Color`               | `"Color"`                 |
//! | `Rect2`/`Rect2i`      | `"Rect2"` / `"Rect2i"`   |
//! | `Transform2D`/`3D`    | `"Transform2D"` / `"Transform3D"` |
//! | `Basis`/`Quaternion`  | `"Basis"` / `"Quaternion"` |
//! | `Plane` / `Aabb`      | `"Plane"` / `"Aabb"`     |
//! | `TypedArray(T)`       | `"Array<{map_type(T)}>"` |
//! | `UntypedArray`        | `"Array<Variant>"`        |
//! | `Dictionary`          | `"Dictionary"`            |
//! | `Packed*Array`        | same name as variant      |
//! | `Callable`/`Signal`   | `"Callable"` / `"Signal"` |
//! | `Variant`             | `"Variant"`               |
//! | `Class(name)`         | `"Gd<{name}>"`           |
//! | `Optional(Class(n))`  | `"Option<Gd<{n}>>"`      |
//! | `Optional(T)`         | `"Option<{map_type(T)}>"` |
//! | `Void`                | `""` → `map_void()` returns `None` |

use crate::shared::InferredType;

/// Translates backend-agnostic [`InferredType`] values into concrete type name
/// strings for the target language.
///
/// Implement this trait once per backend and inject it into the Code Generator.
/// All methods except [`map_type`] have default implementations that delegate
/// to `map_type`.
///
/// [`map_type`]: TypeMap::map_type
pub trait TypeMap: Send + Sync {
    /// Translate any `InferredType` to a target-language type name string.
    ///
    /// This is the only required method. All other methods default to calling
    /// this one with an appropriate `InferredType` wrapper.
    fn map_type(&self, ty: &InferredType) -> String;

    /// Translate a class name to the target-language object reference type.
    ///
    /// e.g. `"Node2D"` → `"Gd<Node2D>"` (Rust + gdext), `"Node2D"` (C#)
    fn map_class(&self, class_name: &str) -> String {
        self.map_type(&InferredType::Class(class_name.to_string()))
    }

    /// Translate a nullable/optional inner type.
    ///
    /// e.g. `Optional(Class("Node2D"))` → `"Option<Gd<Node2D>>"` (Rust), `"Node2D?"` (C#)
    fn map_optional(&self, inner: &InferredType) -> String {
        self.map_type(&InferredType::Optional(Box::new(inner.clone())))
    }

    /// The target-language return type annotation for a void function.
    ///
    /// Returns `None` to omit the annotation entirely (e.g. Rust `fn foo()`),
    /// or `Some(s)` to emit `-> s` (e.g. C# `Some("void")`).
    ///
    /// # Implementor contract — the `""` sentinel
    ///
    /// The default implementation calls `map_type(&InferredType::Void)` and
    /// converts the result as follows:
    /// - `""` (empty string) → `None`
    /// - any non-empty string → `Some(string)`
    ///
    /// Therefore, **any backend that wants `map_void() → None` MUST map
    /// `Void → ""`** in its `map_type` implementation.  A backend that
    /// deliberately maps `Void` to a non-empty string (e.g. `"void"` for C#)
    /// will automatically receive `Some("void")` from this default without
    /// needing to override `map_void`.
    ///
    /// Backends whose `Void` string is non-empty but still want `map_void →
    /// None` must override this method explicitly.
    fn map_void(&self) -> Option<String> {
        let s = self.map_type(&InferredType::Void);
        if s.is_empty() { None } else { Some(s) }
    }

    /// The target-language dynamic/any type.
    ///
    /// e.g. `"Variant"` (Rust + gdext), `"Variant"` (C# + Godot.NET)
    fn map_variant(&self) -> String {
        self.map_type(&InferredType::Variant)
    }

    /// Format a typed array element type.
    ///
    /// e.g. `InferredType::Int` → `"Array<i64>"` (Rust), `"Array<long>"` (C#)
    fn map_typed_array(&self, elem_type: &InferredType) -> String {
        self.map_type(&InferredType::TypedArray(Box::new(elem_type.clone())))
    }
}

#[cfg(test)]
mod tests;
