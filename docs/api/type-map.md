# API: TypeMap Trait (`type_map`)

`TypeMap` translates backend-agnostic `InferredType` values into concrete type name
strings for the target language. It is implemented once per backend and injected into
the Code Generator.

---

## `TypeMap` Trait

```rust
pub trait TypeMap: Send + Sync {
    /// Translate any InferredType to a target-language type name string.
    ///
    /// This is the primary method. All other methods have default implementations
    /// that delegate here, but backends may override them for clarity.
    fn map_type(&self, ty: &InferredType) -> String;

    /// Translate a class name to the target-language object reference type.
    /// e.g. "Node2D" → "Gd<Node2D>" (Rust), "Node2D" (C#)
    fn map_class(&self, class_name: &str) -> String {
        self.map_type(&InferredType::Class(class_name.to_string()))
    }

    /// Translate a nullable/optional class reference.
    /// e.g. Optional(Class("Node2D")) → "Option<Gd<Node2D>>" (Rust), "Node2D?" (C#)
    fn map_optional(&self, inner: &InferredType) -> String {
        self.map_type(&InferredType::Optional(Box::new(inner.clone())))
    }

    /// The target-language return type annotation for a void function.
    ///
    /// Returns None  → omit the return type annotation entirely (e.g. Rust `fn foo()`)
    /// Returns Some  → emit `-> <value>` (e.g. C# `void Foo()` returns Some("void"))
    ///
    /// The Code Generator checks this before emitting `->` and skips it on None.
    fn map_void(&self) -> Option<String> {
        // Default: delegate to map_type and treat "" as None, anything else as Some.
        let s = self.map_type(&InferredType::Void);
        if s.is_empty() { None } else { Some(s) }
    }

    /// The target-language dynamic/any type.
    /// e.g. "Variant" (Rust + gdext), "Variant" (C# + Godot.NET)
    fn map_variant(&self) -> String {
        self.map_type(&InferredType::Variant)
    }

    /// Format a typed array.
    /// e.g. "Array<i64>" (Rust), "Array<long>" (C#)
    fn map_typed_array(&self, elem_type: &InferredType) -> String {
        self.map_type(&InferredType::TypedArray(Box::new(elem_type.clone())))
    }
}
```

---

## Rust + gdext Implementation (`backends/rust_gdext/type_map.rs`)

The built-in backend implementation. Documented here as the reference for what `map_type`
must return for each variant.

```rust
pub struct RustGdextTypeMap;

impl TypeMap for RustGdextTypeMap {
    fn map_type(&self, ty: &InferredType) -> String { ... }
}
```

### Full mapping table

| `InferredType` | `RustGdextTypeMap::map_type` output |
|----------------|-------------------------------------|
| `Int` | `"i64"` |
| `Float` | `"f64"` |
| `Bool` | `"bool"` |
| `GdString` | `"GString"` |
| `StringName` | `"StringName"` |
| `NodePath` | `"NodePath"` |
| `Vector2` | `"Vector2"` |
| `Vector2i` | `"Vector2i"` |
| `Vector3` | `"Vector3"` |
| `Vector3i` | `"Vector3i"` |
| `Vector4` | `"Vector4"` |
| `Color` | `"Color"` |
| `Rect2` | `"Rect2"` |
| `Rect2i` | `"Rect2i"` |
| `Transform2D` | `"Transform2D"` |
| `Transform3D` | `"Transform3D"` |
| `Basis` | `"Basis"` |
| `Quaternion` | `"Quaternion"` |
| `Plane` | `"Plane"` |
| `Aabb` | `"Aabb"` |
| `TypedArray(T)` | `"Array<{map_type(T)}>"` |
| `UntypedArray` | `"Array<Variant>"` |
| `Dictionary` | `"Dictionary"` |
| `PackedByteArray` | `"PackedByteArray"` |
| `PackedInt32Array` | `"PackedInt32Array"` |
| `PackedInt64Array` | `"PackedInt64Array"` |
| `PackedFloat32Array` | `"PackedFloat32Array"` |
| `PackedFloat64Array` | `"PackedFloat64Array"` |
| `PackedStringArray` | `"PackedStringArray"` |
| `PackedVector2Array` | `"PackedVector2Array"` |
| `PackedVector3Array` | `"PackedVector3Array"` |
| `PackedColorArray` | `"PackedColorArray"` |
| `Callable` | `"Callable"` |
| `Signal` | `"Signal"` |
| `Variant` | `"Variant"` |
| `Class(name)` | `"Gd<{name}>"` |
| `Optional(Class(name))` | `"Option<Gd<{name}>>"` |
| `Optional(T)` | `"Option<{map_type(T)}>"` |
| `Void` | `""` → `map_void()` returns `None` → return annotation omitted |

---

## Example Usage in Tests

```rust
#[test]
fn test_map_primitives() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_type(&InferredType::Int), "i64");
    assert_eq!(tm.map_type(&InferredType::Float), "f64");
    assert_eq!(tm.map_type(&InferredType::Bool), "bool");
    assert_eq!(tm.map_type(&InferredType::GdString), "GString");
}

#[test]
fn test_map_class() {
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_class("Node2D"), "Gd<Node2D>");
    assert_eq!(tm.map_class("CharacterBody2D"), "Gd<CharacterBody2D>");
}

#[test]
fn test_map_optional_class() {
    let tm = RustGdextTypeMap;
    let ty = InferredType::Optional(Box::new(InferredType::Class("Label".into())));
    assert_eq!(tm.map_type(&ty), "Option<Gd<Label>>");
}

#[test]
fn test_map_typed_array() {
    let tm = RustGdextTypeMap;
    let ty = InferredType::TypedArray(Box::new(InferredType::Int));
    assert_eq!(tm.map_type(&ty), "Array<i64>");
}

#[test]
fn test_map_void_returns_none_for_rust() {
    // Rust omits the return type annotation for void functions
    let tm = RustGdextTypeMap;
    assert_eq!(tm.map_void(), None);
}
```
