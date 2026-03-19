use super::*;

// ── is_object ────────────────────────────────────────────────────────────

#[test]
fn test_inferred_type_class_is_object() {
    assert!(InferredType::Class("Node".into()).is_object());
}

#[test]
fn test_inferred_type_class_empty_name_is_object() {
    assert!(InferredType::Class(String::new()).is_object());
}

#[test]
fn test_inferred_type_optional_class_is_object() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Sprite2D".into())));
    assert!(ty.is_object());
}

#[test]
fn test_inferred_type_optional_non_class_is_not_object() {
    assert!(!InferredType::Optional(Box::new(InferredType::Int)).is_object());
    assert!(!InferredType::Optional(Box::new(InferredType::Float)).is_object());
    assert!(!InferredType::Optional(Box::new(InferredType::GdString)).is_object());
}

#[test]
fn test_inferred_type_primitives_are_not_objects() {
    let non_objects = [
        InferredType::Int,
        InferredType::Float,
        InferredType::Bool,
        InferredType::GdString,
        InferredType::StringName,
        InferredType::NodePath,
        InferredType::Vector2,
        InferredType::Vector2i,
        InferredType::Vector3,
        InferredType::Vector3i,
        InferredType::Vector4,
        InferredType::Color,
        InferredType::Rect2,
        InferredType::Rect2i,
        InferredType::Transform2D,
        InferredType::Transform3D,
        InferredType::Basis,
        InferredType::Quaternion,
        InferredType::Plane,
        InferredType::Aabb,
        InferredType::Void,
        InferredType::Variant,
    ];
    for ty in non_objects {
        assert!(!ty.is_object(), "{ty:?} should not be an object");
    }
}

#[test]
fn test_inferred_type_collections_are_not_objects() {
    assert!(!InferredType::TypedArray(Box::new(InferredType::Int)).is_object());
    assert!(!InferredType::UntypedArray.is_object());
    assert!(!InferredType::Dictionary.is_object());
    assert!(!InferredType::PackedByteArray.is_object());
    assert!(!InferredType::PackedInt32Array.is_object());
    assert!(!InferredType::PackedInt64Array.is_object());
    assert!(!InferredType::PackedFloat32Array.is_object());
    assert!(!InferredType::PackedFloat64Array.is_object());
    assert!(!InferredType::PackedStringArray.is_object());
    assert!(!InferredType::PackedVector2Array.is_object());
    assert!(!InferredType::PackedVector3Array.is_object());
    assert!(!InferredType::PackedColorArray.is_object());
}

#[test]
fn test_inferred_type_callable_signal_are_not_objects() {
    assert!(!InferredType::Callable.is_object());
    assert!(!InferredType::Signal.is_object());
}

// ── is_primitive ─────────────────────────────────────────────────────────

#[test]
fn test_inferred_type_int_is_primitive() {
    assert!(InferredType::Int.is_primitive());
}

#[test]
fn test_inferred_type_float_is_primitive() {
    assert!(InferredType::Float.is_primitive());
}

#[test]
fn test_inferred_type_bool_is_primitive() {
    assert!(InferredType::Bool.is_primitive());
}

#[test]
fn test_inferred_type_gdstring_is_primitive() {
    assert!(InferredType::GdString.is_primitive());
}

#[test]
fn test_inferred_type_stringname_is_primitive() {
    assert!(InferredType::StringName.is_primitive());
}

#[test]
fn test_inferred_type_nodepath_is_primitive() {
    assert!(InferredType::NodePath.is_primitive());
}

#[test]
fn test_inferred_type_math_types_are_primitive() {
    let math_primitives = [
        InferredType::Vector2,
        InferredType::Vector2i,
        InferredType::Vector3,
        InferredType::Vector3i,
        InferredType::Vector4,
        InferredType::Color,
        InferredType::Rect2,
        InferredType::Rect2i,
        InferredType::Transform2D,
        InferredType::Transform3D,
        InferredType::Basis,
        InferredType::Quaternion,
        InferredType::Plane,
        InferredType::Aabb,
    ];
    for ty in math_primitives {
        assert!(ty.is_primitive(), "{ty:?} should be primitive");
    }
}

#[test]
fn test_inferred_type_class_is_not_primitive() {
    assert!(!InferredType::Class("Foo".into()).is_primitive());
}

#[test]
fn test_inferred_type_optional_is_not_primitive() {
    assert!(!InferredType::Optional(Box::new(InferredType::Int)).is_primitive());
    assert!(!InferredType::Optional(Box::new(InferredType::Class("X".into()))).is_primitive());
}

#[test]
fn test_inferred_type_collections_are_not_primitive() {
    assert!(!InferredType::TypedArray(Box::new(InferredType::Int)).is_primitive());
    assert!(!InferredType::UntypedArray.is_primitive());
    assert!(!InferredType::Dictionary.is_primitive());
    assert!(!InferredType::PackedByteArray.is_primitive());
    assert!(!InferredType::PackedInt32Array.is_primitive());
    assert!(!InferredType::PackedInt64Array.is_primitive());
    assert!(!InferredType::PackedFloat32Array.is_primitive());
    assert!(!InferredType::PackedFloat64Array.is_primitive());
    assert!(!InferredType::PackedStringArray.is_primitive());
    assert!(!InferredType::PackedVector2Array.is_primitive());
    assert!(!InferredType::PackedVector3Array.is_primitive());
    assert!(!InferredType::PackedColorArray.is_primitive());
}

#[test]
fn test_inferred_type_void_is_not_primitive() {
    assert!(!InferredType::Void.is_primitive());
}

#[test]
fn test_inferred_type_variant_is_not_primitive() {
    assert!(!InferredType::Variant.is_primitive());
}

#[test]
fn test_inferred_type_callable_is_not_primitive() {
    assert!(!InferredType::Callable.is_primitive());
}

#[test]
fn test_inferred_type_signal_is_not_primitive() {
    assert!(!InferredType::Signal.is_primitive());
}

// ── unwrap_optional ───────────────────────────────────────────────────────

#[test]
fn test_inferred_type_unwrap_optional_with_class() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
    let inner = ty.unwrap_optional().unwrap();
    assert_eq!(*inner, InferredType::Class("Node".into()));
}

#[test]
fn test_inferred_type_unwrap_optional_with_int() {
    let ty = InferredType::Optional(Box::new(InferredType::Int));
    let inner = ty.unwrap_optional().unwrap();
    assert_eq!(*inner, InferredType::Int);
}

#[test]
fn test_inferred_type_unwrap_optional_with_gdstring() {
    let ty = InferredType::Optional(Box::new(InferredType::GdString));
    assert_eq!(*ty.unwrap_optional().unwrap(), InferredType::GdString);
}

#[test]
fn test_inferred_type_unwrap_optional_nested() {
    // Optional(Optional(Int)) — inner is Optional(Int)
    let inner_opt = InferredType::Optional(Box::new(InferredType::Int));
    let ty = InferredType::Optional(Box::new(inner_opt.clone()));
    assert_eq!(*ty.unwrap_optional().unwrap(), inner_opt);
}

#[test]
fn test_inferred_type_unwrap_optional_on_int_returns_none() {
    assert!(InferredType::Int.unwrap_optional().is_none());
}

#[test]
fn test_inferred_type_unwrap_optional_on_class_returns_none() {
    assert!(InferredType::Class("Foo".into()).unwrap_optional().is_none());
}

#[test]
fn test_inferred_type_unwrap_optional_on_void_returns_none() {
    assert!(InferredType::Void.unwrap_optional().is_none());
}

#[test]
fn test_inferred_type_unwrap_optional_on_variant_returns_none() {
    assert!(InferredType::Variant.unwrap_optional().is_none());
}

#[test]
fn test_inferred_type_unwrap_optional_on_vector2_returns_none() {
    assert!(InferredType::Vector2.unwrap_optional().is_none());
}

// ── class_name ────────────────────────────────────────────────────────────

#[test]
fn test_inferred_type_class_name_on_class() {
    let ty = InferredType::Class("Sprite2D".into());
    assert_eq!(ty.class_name(), Some("Sprite2D"));
}

#[test]
fn test_inferred_type_class_name_on_class_node() {
    assert_eq!(InferredType::Class("Node".into()).class_name(), Some("Node"));
}

#[test]
fn test_inferred_type_class_name_on_optional_class() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Node3D".into())));
    assert_eq!(ty.class_name(), Some("Node3D"));
}

#[test]
fn test_inferred_type_class_name_on_optional_non_class_returns_none() {
    assert!(InferredType::Optional(Box::new(InferredType::Int)).class_name().is_none());
    assert!(InferredType::Optional(Box::new(InferredType::Float)).class_name().is_none());
    assert!(InferredType::Optional(Box::new(InferredType::Vector3)).class_name().is_none());
}

#[test]
fn test_inferred_type_class_name_on_primitives_returns_none() {
    let non_classes = [
        InferredType::Int,
        InferredType::Float,
        InferredType::Bool,
        InferredType::GdString,
        InferredType::Vector2,
        InferredType::Void,
        InferredType::Variant,
    ];
    for ty in non_classes {
        assert!(ty.class_name().is_none(), "{ty:?} should have no class_name");
    }
}

#[test]
fn test_inferred_type_class_name_on_collections_returns_none() {
    assert!(InferredType::TypedArray(Box::new(InferredType::Int)).class_name().is_none());
    assert!(InferredType::UntypedArray.class_name().is_none());
    assert!(InferredType::Dictionary.class_name().is_none());
}

// ── Clone / PartialEq / Eq ────────────────────────────────────────────────

#[test]
fn test_inferred_type_eq_primitives() {
    assert_eq!(InferredType::Int, InferredType::Int);
    assert_eq!(InferredType::Float, InferredType::Float);
    assert_ne!(InferredType::Int, InferredType::Float);
}

#[test]
fn test_inferred_type_eq_class_by_name() {
    assert_eq!(
        InferredType::Class("Foo".into()),
        InferredType::Class("Foo".into()),
    );
    assert_ne!(
        InferredType::Class("Foo".into()),
        InferredType::Class("Bar".into()),
    );
}

#[test]
fn test_inferred_type_eq_typed_array() {
    let a = InferredType::TypedArray(Box::new(InferredType::Int));
    let b = InferredType::TypedArray(Box::new(InferredType::Int));
    let c = InferredType::TypedArray(Box::new(InferredType::Float));
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn test_inferred_type_eq_optional() {
    let a = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
    let b = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
    let c = InferredType::Optional(Box::new(InferredType::Class("Sprite2D".into())));
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn test_inferred_type_clone_preserves_value() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Foo".into())));
    assert_eq!(ty.clone(), ty);
}

#[test]
fn test_inferred_type_debug_all_variants() {
    let variants: Vec<InferredType> = vec![
        InferredType::Int,
        InferredType::Float,
        InferredType::Bool,
        InferredType::GdString,
        InferredType::StringName,
        InferredType::NodePath,
        InferredType::Vector2,
        InferredType::Vector2i,
        InferredType::Vector3,
        InferredType::Vector3i,
        InferredType::Vector4,
        InferredType::Color,
        InferredType::Rect2,
        InferredType::Rect2i,
        InferredType::Transform2D,
        InferredType::Transform3D,
        InferredType::Basis,
        InferredType::Quaternion,
        InferredType::Plane,
        InferredType::Aabb,
        InferredType::TypedArray(Box::new(InferredType::Int)),
        InferredType::UntypedArray,
        InferredType::Dictionary,
        InferredType::PackedByteArray,
        InferredType::PackedInt32Array,
        InferredType::PackedInt64Array,
        InferredType::PackedFloat32Array,
        InferredType::PackedFloat64Array,
        InferredType::PackedStringArray,
        InferredType::PackedVector2Array,
        InferredType::PackedVector3Array,
        InferredType::PackedColorArray,
        InferredType::Callable,
        InferredType::Signal,
        InferredType::Variant,
        InferredType::Class("Node".into()),
        InferredType::Optional(Box::new(InferredType::Class("Node".into()))),
        InferredType::Void,
    ];
    for ty in &variants {
        let _ = format!("{ty:?}"); // must not panic
    }
}
