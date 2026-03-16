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
