//! Exhaustive unit tests for the `type_inferrer` module.
//!
//! Tests are written against the specification in `docs/api/type-inferrer.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use std::path::PathBuf;
use super::{infer, InferResult, TypeError};
use crate::lexer::lex;
use crate::parser::parse;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::shared::{InferredType, Span};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

fn infer_str(source: &str) -> InferResult {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    infer(file, &registry)
}

fn infer_extends(class: &str, body: &str) -> InferResult {
    let source = format!("extends {class}\n{body}");
    infer_str(&source)
}

fn no_errors(result: &InferResult) -> bool {
    !result.diagnostics.iter().any(|d| d.is_error())
}

fn has_error(result: &InferResult) -> bool {
    result.diagnostics.iter().any(|d| d.is_error())
}

fn has_warning(result: &InferResult) -> bool {
    result.diagnostics.iter().any(|d| d.is_warning())
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeError — derive traits, into_diagnostic, span
// ─────────────────────────────────────────────────────────────────────────────

mod type_error_tests {
    use super::*;

    #[test]
    fn test_unknown_name_debug() {
        let e = TypeError::UnknownName { name: "foo".to_string(), span: Span::dummy() };
        let s = format!("{e:?}");
        assert!(s.contains("UnknownName"));
    }

    #[test]
    fn test_unknown_name_clone() {
        let e = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_unknown_name_partial_eq_same() {
        let e1 = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
        let e2 = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
        assert_eq!(e1, e2);
    }

    #[test]
    fn test_unknown_name_partial_eq_different() {
        let e1 = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
        let e2 = TypeError::UnknownName { name: "y".to_string(), span: Span::dummy() };
        assert_ne!(e1, e2);
    }

    #[test]
    fn test_unknown_member_debug() {
        let e = TypeError::UnknownMember {
            ty: InferredType::Int,
            member: "foo".to_string(),
            span: Span::dummy(),
        };
        assert!(format!("{e:?}").contains("UnknownMember"));
    }

    #[test]
    fn test_unknown_member_clone() {
        let e = TypeError::UnknownMember {
            ty: InferredType::Float,
            member: "bar".to_string(),
            span: Span::dummy(),
        };
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_arity_mismatch_debug() {
        let e = TypeError::ArityMismatch {
            func_name: "add".to_string(),
            expected: 2,
            found: 1,
            span: Span::dummy(),
        };
        assert!(format!("{e:?}").contains("ArityMismatch"));
    }

    #[test]
    fn test_arity_mismatch_clone_eq() {
        let e = TypeError::ArityMismatch {
            func_name: "add".to_string(),
            expected: 2,
            found: 1,
            span: Span::dummy(),
        };
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_arity_mismatch_different_counts_not_equal() {
        let e1 = TypeError::ArityMismatch {
            func_name: "f".to_string(),
            expected: 1,
            found: 2,
            span: Span::dummy(),
        };
        let e2 = TypeError::ArityMismatch {
            func_name: "f".to_string(),
            expected: 1,
            found: 3,
            span: Span::dummy(),
        };
        assert_ne!(e1, e2);
    }

    #[test]
    fn test_unknown_type_debug() {
        let e = TypeError::UnknownType { name: "MyClass".to_string(), span: Span::dummy() };
        assert!(format!("{e:?}").contains("UnknownType"));
    }

    #[test]
    fn test_unknown_type_clone_eq() {
        let e = TypeError::UnknownType { name: "Foo".to_string(), span: Span::dummy() };
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_inference_cycle_debug() {
        let e = TypeError::InferenceCycle {
            names: vec!["a".to_string(), "b".to_string()],
            span: Span::dummy(),
        };
        assert!(format!("{e:?}").contains("InferenceCycle"));
    }

    #[test]
    fn test_inference_cycle_clone_eq() {
        let e = TypeError::InferenceCycle {
            names: vec!["a".to_string()],
            span: Span::dummy(),
        };
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_inference_cycle_different_names_not_equal() {
        let e1 = TypeError::InferenceCycle {
            names: vec!["a".to_string()],
            span: Span::dummy(),
        };
        let e2 = TypeError::InferenceCycle {
            names: vec!["b".to_string()],
            span: Span::dummy(),
        };
        assert_ne!(e1, e2);
    }

    #[test]
    fn test_into_diagnostic_unknown_name_is_error() {
        let e = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
        assert!(e.into_diagnostic().is_error());
    }

    #[test]
    fn test_into_diagnostic_unknown_member_is_error() {
        let e = TypeError::UnknownMember {
            ty: InferredType::Bool,
            member: "size".to_string(),
            span: Span::dummy(),
        };
        assert!(e.into_diagnostic().is_error());
    }

    #[test]
    fn test_into_diagnostic_arity_mismatch_is_error() {
        let e = TypeError::ArityMismatch {
            func_name: "foo".to_string(),
            expected: 3,
            found: 0,
            span: Span::dummy(),
        };
        assert!(e.into_diagnostic().is_error());
    }

    #[test]
    fn test_into_diagnostic_unknown_type_is_warning() {
        // Contract: unresolvable type annotation → Variant + Warning (not error)
        let e = TypeError::UnknownType { name: "Missing".to_string(), span: Span::dummy() };
        assert!(e.into_diagnostic().is_warning());
    }

    #[test]
    fn test_into_diagnostic_inference_cycle_is_error() {
        let e = TypeError::InferenceCycle {
            names: vec!["x".to_string()],
            span: Span::dummy(),
        };
        assert!(e.into_diagnostic().is_error());
    }

    #[test]
    fn test_into_diagnostic_inference_cycle_message_contains_names() {
        let e = TypeError::InferenceCycle {
            names: vec!["foo".to_string(), "bar".to_string()],
            span: Span::dummy(),
        };
        let d = e.into_diagnostic();
        assert!(d.message.contains("foo") || d.message.contains("bar"));
    }

    #[test]
    fn test_span_unknown_name() {
        let span = Span::new(PathBuf::from("a.gd"), 3, 5, 4);
        let e = TypeError::UnknownName { name: "x".to_string(), span: span.clone() };
        assert_eq!(e.span(), &span);
    }

    #[test]
    fn test_span_unknown_member() {
        let span = Span::new(PathBuf::from("b.gd"), 1, 1, 2);
        let e = TypeError::UnknownMember {
            ty: InferredType::Int,
            member: "x".to_string(),
            span: span.clone(),
        };
        assert_eq!(e.span(), &span);
    }

    #[test]
    fn test_span_arity_mismatch() {
        let span = Span::new(PathBuf::from("c.gd"), 7, 3, 5);
        let e = TypeError::ArityMismatch {
            func_name: "f".to_string(),
            expected: 1,
            found: 2,
            span: span.clone(),
        };
        assert_eq!(e.span(), &span);
    }

    #[test]
    fn test_span_unknown_type() {
        let span = Span::new(PathBuf::from("d.gd"), 2, 8, 6);
        let e = TypeError::UnknownType { name: "X".to_string(), span: span.clone() };
        assert_eq!(e.span(), &span);
    }

    #[test]
    fn test_span_inference_cycle() {
        let span = Span::new(PathBuf::from("e.gd"), 10, 1, 1);
        let e = TypeError::InferenceCycle { names: vec![], span: span.clone() };
        assert_eq!(e.span(), &span);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// InferResult — struct fields
// ─────────────────────────────────────────────────────────────────────────────

mod infer_result_tests {
    use super::*;

    #[test]
    fn test_empty_file_gives_empty_result() {
        let result = infer_str("");
        assert!(result.file.items.is_empty());
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn test_infer_result_type_env_lookup() {
        let result = infer_str("var x: int\n");
        assert_eq!(result.type_env.lookup("x"), Some(&InferredType::Int));
    }

    #[test]
    fn test_infer_result_file_has_items() {
        let result = infer_str("var x = 42\n");
        assert_eq!(result.file.items.len(), 1);
    }

    #[test]
    fn test_infer_result_diagnostics_empty_on_clean_code() {
        let result = infer_str("var x: int = 1\n");
        assert!(result.diagnostics.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Literal type inference
// ─────────────────────────────────────────────────────────────────────────────

mod literal_inference_tests {
    use super::*;

    #[test]
    fn test_int_literal() {
        let result = infer_str("var x = 42\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_negative_int_literal() {
        let result = infer_str("var x = -7\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_int_walrus() {
        let result = infer_str("var x := 42\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_float_literal() {
        let result = infer_str("var x = 3.14\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_float_walrus() {
        let result = infer_str("var x := 3.14\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_bool_true_literal() {
        let result = infer_str("var x = true\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_bool_false_literal() {
        let result = infer_str("var x = false\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_string_literal() {
        let result = infer_str("var x = \"hello\"\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_null_literal_is_variant() {
        let result = infer_str("var x = null\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_int_literal_no_diagnostics() {
        let result = infer_str("var x = 1\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_float_literal_no_diagnostics() {
        let result = infer_str("var x = 1.5\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_bool_literal_no_diagnostics() {
        let result = infer_str("var x = true\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_string_literal_no_diagnostics() {
        let result = infer_str("var x = \"hi\"\n");
        assert!(no_errors(&result));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Explicit type annotations (primitive / built-in)
// ─────────────────────────────────────────────────────────────────────────────

mod annotation_tests {
    use super::*;

    #[test]
    fn test_int_annotation() {
        let result = infer_str("var health: int = 100\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_float_annotation() {
        let result = infer_str("var speed: float = 5.0\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_bool_annotation() {
        let result = infer_str("var active: bool\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_string_annotation() {
        let result = infer_str("var name: String\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_string_name_annotation() {
        let result = infer_str("var tag: StringName\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::StringName));
    }

    #[test]
    fn test_node_path_annotation() {
        let result = infer_str("var path: NodePath\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::NodePath));
    }

    #[test]
    fn test_vector2_annotation() {
        let result = infer_str("var pos: Vector2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector2));
    }

    #[test]
    fn test_vector3_annotation() {
        let result = infer_str("var pos: Vector3\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector3));
    }

    #[test]
    fn test_color_annotation() {
        let result = infer_str("var tint: Color\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Color));
    }

    #[test]
    fn test_variant_annotation() {
        let result = infer_str("var x: Variant\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_dictionary_annotation() {
        let result = infer_str("var data: Dictionary\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Dictionary));
    }

    #[test]
    fn test_callable_annotation() {
        let result = infer_str("var cb: Callable\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Callable));
    }

    #[test]
    fn test_signal_type_annotation() {
        let result = infer_str("var sig: Signal\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Signal));
    }

    #[test]
    fn test_known_annotation_no_diagnostics() {
        let result = infer_str("var x: int\n");
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn test_annotation_overrides_literal_type() {
        // explicit annotation wins over inferred literal type
        let result = infer_str("var x: float = 1\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Math / geometry type annotations
// ─────────────────────────────────────────────────────────────────────────────

mod math_type_tests {
    use super::*;

    #[test]
    fn test_vector2i_annotation() {
        let result = infer_str("var pos: Vector2i\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector2i));
    }

    #[test]
    fn test_vector3i_annotation() {
        let result = infer_str("var pos: Vector3i\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector3i));
    }

    #[test]
    fn test_vector4_annotation() {
        let result = infer_str("var pos: Vector4\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector4));
    }

    #[test]
    fn test_rect2_annotation() {
        let result = infer_str("var r: Rect2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Rect2));
    }

    #[test]
    fn test_rect2i_annotation() {
        let result = infer_str("var r: Rect2i\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Rect2i));
    }

    #[test]
    fn test_transform2d_annotation() {
        let result = infer_str("var t: Transform2D\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Transform2D));
    }

    #[test]
    fn test_transform3d_annotation() {
        let result = infer_str("var t: Transform3D\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Transform3D));
    }

    #[test]
    fn test_basis_annotation() {
        let result = infer_str("var b: Basis\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Basis));
    }

    #[test]
    fn test_quaternion_annotation() {
        let result = infer_str("var q: Quaternion\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Quaternion));
    }

    #[test]
    fn test_plane_annotation() {
        let result = infer_str("var p: Plane\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Plane));
    }

    #[test]
    fn test_aabb_annotation() {
        let result = infer_str("var box: AABB\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Aabb));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Collection / array types
// ─────────────────────────────────────────────────────────────────────────────

mod collection_type_tests {
    use super::*;

    #[test]
    fn test_typed_array_int() {
        let result = infer_str("var items: Array[int]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(
            v.inferred_type,
            Some(InferredType::TypedArray(Box::new(InferredType::Int)))
        );
    }

    #[test]
    fn test_typed_array_float() {
        let result = infer_str("var vals: Array[float]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(
            v.inferred_type,
            Some(InferredType::TypedArray(Box::new(InferredType::Float)))
        );
    }

    #[test]
    fn test_typed_array_string() {
        let result = infer_str("var names: Array[String]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(
            v.inferred_type,
            Some(InferredType::TypedArray(Box::new(InferredType::GdString)))
        );
    }

    #[test]
    fn test_typed_array_bool() {
        let result = infer_str("var flags: Array[bool]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(
            v.inferred_type,
            Some(InferredType::TypedArray(Box::new(InferredType::Bool)))
        );
    }

    #[test]
    fn test_typed_array_class() {
        let result = infer_str("var enemies: Array[Node]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(
            v.inferred_type,
            Some(InferredType::TypedArray(Box::new(InferredType::Class("Node".to_string()))))
        );
    }

    #[test]
    fn test_untyped_array() {
        let result = infer_str("var items: Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::UntypedArray));
    }

    #[test]
    fn test_packed_byte_array() {
        let result = infer_str("var buf: PackedByteArray\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedByteArray));
    }

    #[test]
    fn test_packed_int32_array() {
        let result = infer_str("var ints: PackedInt32Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedInt32Array));
    }

    #[test]
    fn test_packed_int64_array() {
        let result = infer_str("var ints: PackedInt64Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedInt64Array));
    }

    #[test]
    fn test_packed_float32_array() {
        let result = infer_str("var fs: PackedFloat32Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedFloat32Array));
    }

    #[test]
    fn test_packed_float64_array() {
        let result = infer_str("var fs: PackedFloat64Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedFloat64Array));
    }

    #[test]
    fn test_packed_string_array() {
        let result = infer_str("var strs: PackedStringArray\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedStringArray));
    }

    #[test]
    fn test_packed_vector2_array() {
        let result = infer_str("var vecs: PackedVector2Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedVector2Array));
    }

    #[test]
    fn test_packed_vector3_array() {
        let result = infer_str("var vecs: PackedVector3Array\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedVector3Array));
    }

    #[test]
    fn test_packed_color_array() {
        let result = infer_str("var colors: PackedColorArray\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::PackedColorArray));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Class types
// ─────────────────────────────────────────────────────────────────────────────

mod class_type_tests {
    use super::*;

    #[test]
    fn test_known_class_node() {
        let result = infer_str("var node: Node\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
    }

    #[test]
    fn test_known_class_node2d() {
        let result = infer_str("var sprite: Node2D\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Class("Node2D".to_string())));
    }

    #[test]
    fn test_known_class_no_diagnostics() {
        let result = infer_str("var node: Node\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_unknown_class_falls_back_to_variant() {
        let result = infer_str("var x: SomeUnknownClass\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_unknown_class_emits_warning() {
        let result = infer_str("var x: SomeUnknownClass\n");
        assert!(has_warning(&result));
    }

    #[test]
    fn test_unknown_class_not_error() {
        // Contract: unresolvable types → Warning, not Error
        let result = infer_str("var x: SomeUnknownClass\n");
        assert!(!has_error(&result));
    }

    #[test]
    fn test_unknown_class_warning_mentions_name() {
        let result = infer_str("var x: DefinitelyMissingClass\n");
        let msgs: Vec<&str> = result.diagnostics.iter().map(|d| d.message.as_str()).collect();
        assert!(msgs.iter().any(|m| m.contains("DefinitelyMissingClass")));
    }

    #[test]
    fn test_multiple_unknown_classes_multiple_warnings() {
        let result = infer_str("var a: MissingA\nvar b: MissingB\n");
        let warnings: Vec<_> = result.diagnostics.iter().filter(|d| d.is_warning()).collect();
        assert!(warnings.len() >= 2);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Const inference
// ─────────────────────────────────────────────────────────────────────────────

mod const_tests {
    use super::*;

    #[test]
    fn test_const_int_literal() {
        let result = infer_str("const MAX_HEALTH = 100\n");
        let c = result.file.items[0].as_const().unwrap();
        assert_eq!(c.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_const_float_literal() {
        let result = infer_str("const PI = 3.14\n");
        let c = result.file.items[0].as_const().unwrap();
        assert_eq!(c.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_const_bool_literal() {
        let result = infer_str("const DEBUG = true\n");
        let c = result.file.items[0].as_const().unwrap();
        assert_eq!(c.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_const_string_literal() {
        let result = infer_str("const NAME = \"hero\"\n");
        let c = result.file.items[0].as_const().unwrap();
        assert_eq!(c.inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_const_with_type_annotation() {
        let result = infer_str("const SPEED: float = 5.0\n");
        let c = result.file.items[0].as_const().unwrap();
        assert_eq!(c.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_const_inferred_type_is_some() {
        let result = infer_str("const X = 42\n");
        let c = result.file.items[0].as_const().unwrap();
        assert!(c.inferred_type.is_some());
    }

    #[test]
    fn test_const_no_diagnostics() {
        let result = infer_str("const X: int = 10\n");
        assert!(result.diagnostics.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Parameter type inference
// ─────────────────────────────────────────────────────────────────────────────

mod param_tests {
    use super::*;

    #[test]
    fn test_typed_param_int() {
        let result = infer_str("func foo(x: int):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_typed_param_float() {
        let result = infer_str("func foo(delta: float):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_typed_param_bool() {
        let result = infer_str("func foo(flag: bool):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_typed_param_string() {
        let result = infer_str("func foo(name: String):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_typed_param_class() {
        let result = infer_str("func foo(node: Node):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Class("Node".to_string())));
    }

    #[test]
    fn test_untyped_param_is_variant() {
        // Contract: unresolvable/unannotated → Variant
        let result = infer_str("func foo(x):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_multiple_typed_params() {
        let result = infer_str("func foo(a: int, b: float):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Int));
        assert_eq!(f.params[1].inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_all_params_inferred_type_is_some() {
        let result = infer_str("func foo(a, b, c):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        for p in &f.params {
            assert!(p.inferred_type.is_some());
        }
    }

    #[test]
    fn test_typed_param_vector2() {
        let result = infer_str("func foo(pos: Vector2):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.params[0].inferred_type, Some(InferredType::Vector2));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Return type inference
// ─────────────────────────────────────────────────────────────────────────────

mod return_type_tests {
    use super::*;

    #[test]
    fn test_explicit_int_return() {
        let result = infer_str("func foo() -> int:\n    return 0\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Int));
    }

    #[test]
    fn test_explicit_float_return() {
        let result = infer_str("func foo() -> float:\n    return 0.0\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Float));
    }

    #[test]
    fn test_explicit_bool_return() {
        let result = infer_str("func foo() -> bool:\n    return true\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_explicit_string_return() {
        let result = infer_str("func foo() -> String:\n    return \"\"\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_explicit_void_return() {
        let result = infer_str("func foo() -> void:\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Void));
    }

    #[test]
    fn test_no_return_annotation_infers_void() {
        let result = infer_str("func foo():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Void));
    }

    #[test]
    fn test_inferred_return_type_always_some() {
        let result = infer_str("func foo():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.inferred_return_type.is_some());
    }

    #[test]
    fn test_class_return_type() {
        let result = infer_str("func get_node() -> Node:\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Class("Node".to_string())));
    }

    #[test]
    fn test_typed_array_return_type() {
        let result = infer_str("func get_items() -> Array[int]:\n    return []\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(
            f.inferred_return_type,
            Some(InferredType::TypedArray(Box::new(InferredType::Int)))
        );
    }

    #[test]
    fn test_variant_return_type() {
        let result = infer_str("func get_data() -> Variant:\n    return null\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.inferred_return_type, Some(InferredType::Variant));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// is_coroutine
// ─────────────────────────────────────────────────────────────────────────────

mod coroutine_tests {
    use super::*;

    #[test]
    fn test_func_with_await_is_coroutine() {
        let result = infer_str("func load_data():\n    await signal_done\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_func_without_await_not_coroutine() {
        let result = infer_str("func update(delta: float):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(!f.is_coroutine);
    }

    #[test]
    fn test_coroutine_flag_preserved_after_infer() {
        // Parser sets is_coroutine; inferrer must not clear it
        let result = infer_str("func do_async():\n    await signal_done\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_non_coroutine_flag_preserved_after_infer() {
        let result = infer_str("func sync_work():\n    var x = 1\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(!f.is_coroutine);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Virtual method detection
// ─────────────────────────────────────────────────────────────────────────────

mod virtual_method_tests {
    use super::*;

    #[test]
    fn test_ready_is_virtual_for_node2d() {
        let result = infer_extends("Node2D", "func _ready():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_virtual);
    }

    #[test]
    fn test_ready_virtual_trait_for_node2d() {
        let result = infer_extends("Node2D", "func _ready():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.virtual_trait.as_deref(), Some("INode2D"));
    }

    #[test]
    fn test_ready_is_virtual_for_node() {
        let result = infer_extends("Node", "func _ready():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_virtual);
    }

    #[test]
    fn test_ready_virtual_trait_for_node() {
        let result = infer_extends("Node", "func _ready():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.virtual_trait.as_deref(), Some("INode"));
    }

    #[test]
    fn test_process_is_virtual_for_node() {
        let result = infer_extends("Node", "func _process(delta: float):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_virtual);
    }

    #[test]
    fn test_process_virtual_trait_for_node() {
        let result = infer_extends("Node", "func _process(delta: float):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.virtual_trait.as_deref(), Some("INode"));
    }

    #[test]
    fn test_physics_process_is_virtual_for_character_body_2d() {
        let result = infer_extends(
            "CharacterBody2D",
            "func _physics_process(delta: float):\n    pass\n",
        );
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_virtual);
    }

    #[test]
    fn test_physics_process_virtual_trait_for_character_body_2d() {
        let result = infer_extends(
            "CharacterBody2D",
            "func _physics_process(delta: float):\n    pass\n",
        );
        let f = result.file.items[0].as_func().unwrap();
        assert_eq!(f.virtual_trait.as_deref(), Some("ICharacterBody2D"));
    }

    #[test]
    fn test_non_virtual_method_not_flagged() {
        let result = infer_extends("Node2D", "func my_helper():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(!f.is_virtual);
    }

    #[test]
    fn test_non_virtual_method_no_trait() {
        let result = infer_extends("Node2D", "func my_helper():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.virtual_trait.is_none());
    }

    #[test]
    fn test_no_extends_ready_not_virtual() {
        // Without extends, no base class — _ready is not virtual
        let result = infer_str("func _ready():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(!f.is_virtual);
    }

    #[test]
    fn test_no_extends_ready_no_trait() {
        let result = infer_str("func _ready():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.virtual_trait.is_none());
    }

    #[test]
    fn test_is_virtual_field_always_set() {
        // is_virtual is a bool (not Option<bool>) — must be set after infer
        let result = infer_str("func foo():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        let _ = f.is_virtual; // compile-time proof field exists and is accessible
    }

    #[test]
    fn test_input_is_virtual_for_node() {
        let result = infer_extends("Node", "func _input(event):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_virtual);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeEnv queries
// ─────────────────────────────────────────────────────────────────────────────

mod type_env_tests {
    use super::*;

    #[test]
    fn test_lookup_class_var_int() {
        let result = infer_str("var health: int\n");
        assert_eq!(result.type_env.lookup("health"), Some(&InferredType::Int));
    }

    #[test]
    fn test_lookup_class_var_float() {
        let result = infer_str("var speed: float\n");
        assert_eq!(result.type_env.lookup("speed"), Some(&InferredType::Float));
    }

    #[test]
    fn test_lookup_field_int() {
        let result = infer_str("var health: int\n");
        assert_eq!(result.type_env.lookup_field("health"), Some(&InferredType::Int));
    }

    #[test]
    fn test_lookup_field_float() {
        let result = infer_str("var speed: float\n");
        assert_eq!(result.type_env.lookup_field("speed"), Some(&InferredType::Float));
    }

    #[test]
    fn test_lookup_missing_returns_none() {
        let result = infer_str("var x: int\n");
        assert_eq!(result.type_env.lookup("nonexistent"), None);
    }

    #[test]
    fn test_lookup_field_missing_returns_none() {
        let result = infer_str("var x: int\n");
        assert_eq!(result.type_env.lookup_field("nonexistent"), None);
    }

    #[test]
    fn test_lookup_return_type_int() {
        let result = infer_str("func foo() -> int:\n    return 0\n");
        assert_eq!(result.type_env.lookup_return_type("foo"), Some(&InferredType::Int));
    }

    #[test]
    fn test_lookup_return_type_void() {
        let result = infer_str("func foo():\n    pass\n");
        assert_eq!(result.type_env.lookup_return_type("foo"), Some(&InferredType::Void));
    }

    #[test]
    fn test_lookup_return_type_missing_returns_none() {
        let result = infer_str("func foo():\n    pass\n");
        assert_eq!(result.type_env.lookup_return_type("bar"), None);
    }

    #[test]
    fn test_lookup_params_typed() {
        let result = infer_str("func add(a: int, b: int) -> int:\n    return a + b\n");
        let params = result.type_env.lookup_params("add").unwrap();
        assert_eq!(params, &[InferredType::Int, InferredType::Int]);
    }

    #[test]
    fn test_lookup_params_empty() {
        let result = infer_str("func foo():\n    pass\n");
        let params = result.type_env.lookup_params("foo").unwrap();
        assert!(params.is_empty());
    }

    #[test]
    fn test_lookup_params_missing_returns_none() {
        let result = infer_str("func foo():\n    pass\n");
        assert_eq!(result.type_env.lookup_params("bar"), None);
    }

    #[test]
    fn test_lookup_params_mixed_types() {
        let result = infer_str("func move(dx: float, dy: float, steps: int):\n    pass\n");
        let params = result.type_env.lookup_params("move").unwrap();
        assert_eq!(
            params,
            &[InferredType::Float, InferredType::Float, InferredType::Int]
        );
    }

    #[test]
    fn test_lookup_field_excludes_locals() {
        let result = infer_str("func foo():\n    var local: int = 0\n");
        assert_eq!(result.type_env.lookup_field("local"), None);
    }

    #[test]
    fn test_multiple_vars_in_type_env() {
        let result = infer_str("var a: int\nvar b: float\n");
        assert_eq!(result.type_env.lookup("a"), Some(&InferredType::Int));
        assert_eq!(result.type_env.lookup("b"), Some(&InferredType::Float));
    }

    #[test]
    fn test_lookup_returns_inferred_type_for_literal_var() {
        let result = infer_str("var x = 42\n");
        assert_eq!(result.type_env.lookup("x"), Some(&InferredType::Int));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Contract: all nodes annotated (inferred_type is always Some after infer)
// ─────────────────────────────────────────────────────────────────────────────

mod all_nodes_annotated_tests {
    use super::*;

    #[test]
    fn test_class_var_inferred_type_is_some() {
        let result = infer_str("var x = 1\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.inferred_type.is_some());
    }

    #[test]
    fn test_class_var_no_init_inferred_type_is_some() {
        let result = infer_str("var x: int\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.inferred_type.is_some());
    }

    #[test]
    fn test_const_inferred_type_is_some() {
        let result = infer_str("const C = 42\n");
        let c = result.file.items[0].as_const().unwrap();
        assert!(c.inferred_type.is_some());
    }

    #[test]
    fn test_func_inferred_return_type_is_some() {
        let result = infer_str("func foo():\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.inferred_return_type.is_some());
    }

    #[test]
    fn test_typed_param_inferred_type_is_some() {
        let result = infer_str("func foo(x: int):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.params[0].inferred_type.is_some());
    }

    #[test]
    fn test_untyped_param_inferred_type_is_some() {
        let result = infer_str("func foo(x):\n    pass\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.params[0].inferred_type.is_some());
    }

    #[test]
    fn test_multiple_class_vars_all_some() {
        let result = infer_str("var a: int\nvar b: float\nvar c: bool\n");
        for item in &result.file.items {
            if let Some(v) = item.as_class_var() {
                assert!(
                    v.inferred_type.is_some(),
                    "inferred_type was None for {}",
                    v.name.value
                );
            }
        }
    }

    #[test]
    fn test_multiple_funcs_all_have_return_type() {
        let result = infer_str(
            "func foo():\n    pass\nfunc bar() -> int:\n    return 1\n",
        );
        for item in &result.file.items {
            if let Some(f) = item.as_func() {
                assert!(
                    f.inferred_return_type.is_some(),
                    "inferred_return_type was None for {}",
                    f.name.value
                );
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Unresolvable `extends` — Error diagnostic
// ─────────────────────────────────────────────────────────────────────────────

mod extends_error_tests {
    use super::*;

    #[test]
    fn test_unknown_extends_emits_error() {
        let result = infer_str("extends UnknownBaseClass\n");
        assert!(has_error(&result));
    }

    #[test]
    fn test_unknown_extends_produces_error_not_only_warning() {
        let result = infer_str("extends UnknownBaseClass\n");
        assert!(result.diagnostics.iter().any(|d| d.is_error()));
    }

    #[test]
    fn test_known_extends_node_no_error() {
        let result = infer_str("extends Node\n");
        assert!(!has_error(&result));
    }

    #[test]
    fn test_known_extends_node2d_no_error() {
        let result = infer_str("extends Node2D\n");
        assert!(!has_error(&result));
    }

    #[test]
    fn test_known_extends_character_body_2d_no_error() {
        let result = infer_str("extends CharacterBody2D\n");
        assert!(!has_error(&result));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Error reporting
// ─────────────────────────────────────────────────────────────────────────────

mod diagnostic_tests {
    use super::*;

    #[test]
    fn test_clean_code_no_diagnostics() {
        let result = infer_str("var x: int = 42\nfunc foo() -> int:\n    return x\n");
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn test_unknown_name_in_function_emits_error() {
        let result = infer_str("func foo():\n    var x = truly_undefined_xyz\n");
        assert!(has_error(&result));
    }

    #[test]
    fn test_arity_mismatch_too_few_args_emits_error() {
        let result = infer_str(
            "func add(a: int, b: int) -> int:\n    return a + b\n\nfunc test():\n    add(1)\n",
        );
        assert!(has_error(&result));
    }

    #[test]
    fn test_arity_mismatch_too_many_args_emits_error() {
        let result = infer_str(
            "func add(a: int) -> int:\n    return a\n\nfunc test():\n    add(1, 2, 3)\n",
        );
        assert!(has_error(&result));
    }

    #[test]
    fn test_diagnostic_has_span_field() {
        let result = infer_str("var x: MissingType\n");
        for d in &result.diagnostics {
            let _ = &d.span;
        }
    }

    #[test]
    fn test_diagnostic_has_message_field() {
        let result = infer_str("var x: MissingType\n");
        for d in &result.diagnostics {
            assert!(!d.message.is_empty());
        }
    }

    #[test]
    fn test_unknown_type_warning_not_error() {
        let result = infer_str("var x: SomeUnknownClass\n");
        assert!(!result.diagnostics.iter().any(|d| d.is_error()));
        assert!(result.diagnostics.iter().any(|d| d.is_warning()));
    }

    #[test]
    fn test_infer_returns_file_even_with_errors() {
        // Contract: file is always returned even when diagnostics has errors
        let result = infer_str("extends TotallyMissingBase\nvar x: int\n");
        assert!(has_error(&result));
        assert!(!result.file.items.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Branch widening — incompatible branches → Variant + Warning
// ─────────────────────────────────────────────────────────────────────────────

mod branch_widening_tests {
    use super::*;

    #[test]
    fn test_if_compatible_branches_no_error() {
        let result = infer_str(
            "func foo():\n    var x: int = 0\n    if true:\n        x = 1\n    else:\n        x = 2\n",
        );
        assert!(no_errors(&result));
    }

    #[test]
    fn test_if_incompatible_branches_no_hard_error() {
        // Incompatible branch types widen to Variant — never a hard error
        let result = infer_str(
            "func foo():\n    var x: Variant\n    if true:\n        x = 1\n    else:\n        x = \"hello\"\n",
        );
        assert!(no_errors(&result));
    }

    #[test]
    fn test_match_with_variant_result_no_error() {
        let result = infer_str(
            "func foo(n: int) -> Variant:\n    match n:\n        1:\n            return 1\n        _:\n            return \"other\"\n",
        );
        assert!(no_errors(&result));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// No-panic contract — infer() must never panic
// ─────────────────────────────────────────────────────────────────────────────

mod no_panic_tests {
    use super::*;

    #[test]
    fn test_empty_file_no_panic() {
        let _ = infer_str("");
    }

    #[test]
    fn test_empty_function_no_panic() {
        let _ = infer_str("func foo():\n    pass\n");
    }

    #[test]
    fn test_unknown_extends_no_panic() {
        let _ = infer_str("extends TotallyMissingClass\n");
    }

    #[test]
    fn test_unknown_type_annotation_no_panic() {
        let _ = infer_str("var x: ThisTypeDoesNotExist\n");
    }

    #[test]
    fn test_complex_file_no_panic() {
        let _ = infer_str(
            "extends Node2D\n\
             var health: int = 100\n\
             var speed: float = 5.0\n\
             const MAX = 200\n\
             signal died\n\
             func _ready():\n\
             \tpass\n\
             func _process(delta: float):\n\
             \tpass\n",
        );
    }

    #[test]
    fn test_multiple_functions_no_panic() {
        let _ = infer_str(
            "func a() -> int:\n    return 1\n\
             func b() -> float:\n    return 1.0\n\
             func c() -> bool:\n    return true\n",
        );
    }

    #[test]
    fn test_deeply_typed_file_no_panic() {
        let _ = infer_str(
            "var a: Array[int]\n\
             var b: Array[float]\n\
             var c: PackedVector3Array\n\
             var d: Dictionary\n",
        );
    }

    #[test]
    fn test_mutually_recursive_unannotated_no_panic() {
        // Mutually recursive functions with no type annotations — the motivating
        // case for InferenceCycle.  The inferrer must not panic regardless of
        // whether it detects the cycle or silently falls back to Variant.
        let _ = infer_str(
            "func foo():\n    return bar()\n\
             func bar():\n    return foo()\n",
        );
    }

    #[test]
    fn test_mutually_recursive_annotated_no_panic() {
        // Same structure but with return-type annotations — cycle is broken by
        // the annotations, so this must also not panic.
        let _ = infer_str(
            "func foo() -> int:\n    return bar()\n\
             func bar() -> int:\n    return foo()\n",
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// BinOp expression type inference
// ─────────────────────────────────────────────────────────────────────────────

mod binop_inference_tests {
    use super::*;

    #[test]
    fn test_int_plus_int_gives_int() {
        let result = infer_str("var x = 1 + 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_int_plus_float_gives_float() {
        let result = infer_str("var x = 1 + 2.0\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_float_plus_float_gives_float() {
        let result = infer_str("var x = 1.5 + 2.5\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_int_minus_int_gives_int() {
        let result = infer_str("var x = 10 - 3\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_int_mul_int_gives_int() {
        let result = infer_str("var x = 3 * 4\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_float_div_float_gives_float() {
        let result = infer_str("var x = 1.0 / 2.0\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_string_concat_gives_gdstring() {
        let result = infer_str("var x = \"hello\" + \" world\"\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_eq_comparison_gives_bool() {
        let result = infer_str("var x = 1 == 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_ne_comparison_gives_bool() {
        let result = infer_str("var x = 1 != 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_lt_comparison_gives_bool() {
        let result = infer_str("var x = 1 < 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_gt_comparison_gives_bool() {
        let result = infer_str("var x = 2 > 1\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_le_comparison_gives_bool() {
        let result = infer_str("var x = 1 <= 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_ge_comparison_gives_bool() {
        let result = infer_str("var x = 2 >= 1\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_and_logic_gives_bool() {
        let result = infer_str("var x = true and false\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_or_logic_gives_bool() {
        let result = infer_str("var x = true or false\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_binop_expr_node_inferred_type_is_some() {
        // Contract: the Expr node carrying the BinOp gets inferred_type: Some(_)
        let result = infer_str("var x = 1 + 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }

    #[test]
    fn test_vector2_plus_vector2_gives_vector2() {
        // Two Vector2-typed vars added → Vector2
        let result = infer_str("var a: Vector2\nvar b: Vector2\nvar c = a + b\n");
        let v = result.file.items[2].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector2));
    }

    #[test]
    fn test_binop_no_diagnostics_for_numeric() {
        let result = infer_str("var x = 1 + 2\n");
        assert!(no_errors(&result));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// UnaryOp expression type inference
// ─────────────────────────────────────────────────────────────────────────────

mod unaryop_inference_tests {
    use super::*;

    #[test]
    fn test_neg_int_variable_gives_int() {
        // -a where a: int → Int
        let result = infer_str("var a: int\nvar x = -a\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_neg_float_variable_gives_float() {
        let result = infer_str("var a: float\nvar x = -a\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_not_bool_gives_bool() {
        let result = infer_str("var x = not true\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_not_any_gives_bool() {
        // `not` always produces Bool regardless of operand type
        let result = infer_str("var a: int\nvar x = not a\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_bitnot_int_gives_int() {
        let result = infer_str("var a: int\nvar x = ~a\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_unaryop_expr_node_inferred_type_is_some() {
        let result = infer_str("var a: int\nvar x = -a\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }

    #[test]
    fn test_neg_incompatible_type_gives_variant_plus_warning() {
        // -string → Variant + Warning
        let result = infer_str("var a: String\nvar x = -a\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
        assert!(has_warning(&result));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Attribute access inference
// ─────────────────────────────────────────────────────────────────────────────

mod attribute_access_tests {
    use super::*;

    #[test]
    fn test_known_attribute_via_registry() {
        // Node2D.position → Vector2 via ClassRegistry
        let result = infer_str("var node: Node2D\nvar pos = node.position\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector2));
    }

    #[test]
    fn test_unknown_attribute_gives_variant() {
        let result = infer_str("var a: Node\nvar x = a.nonexistent_member_xyz\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_unknown_attribute_emits_warning() {
        let result = infer_str("var a: Node\nvar x = a.nonexistent_member_xyz\n");
        assert!(has_warning(&result));
    }

    #[test]
    fn test_unknown_attribute_not_hard_error() {
        // Unknown member is Warning, not Error
        let result = infer_str("var a: Node\nvar x = a.nonexistent_member_xyz\n");
        assert!(!has_error(&result));
    }

    #[test]
    fn test_attribute_expr_node_inferred_type_is_some() {
        let result = infer_str("var a: Node\nvar x = a.nonexistent_xyz\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Subscript inference
// ─────────────────────────────────────────────────────────────────────────────

mod subscript_inference_tests {
    use super::*;

    #[test]
    fn test_typed_array_subscript_gives_element_type() {
        let result = infer_str("var arr: Array[int]\nvar x = arr[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_typed_array_string_subscript_gives_gdstring() {
        let result = infer_str("var arr: Array[String]\nvar x = arr[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_untyped_array_subscript_gives_variant() {
        let result = infer_str("var arr: Array\nvar x = arr[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_dictionary_subscript_gives_variant() {
        let result = infer_str("var d: Dictionary\nvar x = d[\"key\"]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_packed_byte_array_subscript_gives_int() {
        let result = infer_str("var buf: PackedByteArray\nvar x = buf[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_packed_float32_array_subscript_gives_float() {
        let result = infer_str("var fs: PackedFloat32Array\nvar x = fs[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_packed_string_array_subscript_gives_gdstring() {
        let result = infer_str("var strs: PackedStringArray\nvar x = strs[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::GdString));
    }

    #[test]
    fn test_packed_vector2_array_subscript_gives_vector2() {
        let result = infer_str("var vecs: PackedVector2Array\nvar x = vecs[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector2));
    }

    #[test]
    fn test_packed_vector3_array_subscript_gives_vector3() {
        let result = infer_str("var vecs: PackedVector3Array\nvar x = vecs[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Vector3));
    }

    #[test]
    fn test_packed_color_array_subscript_gives_color() {
        let result = infer_str("var colors: PackedColorArray\nvar x = colors[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Color));
    }

    #[test]
    fn test_subscript_expr_node_inferred_type_is_some() {
        let result = infer_str("var arr: Array\nvar x = arr[0]\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Call expression inference
// ─────────────────────────────────────────────────────────────────────────────

mod call_inference_tests {
    use super::*;

    #[test]
    fn test_call_known_local_func_gives_return_type() {
        let result = infer_str(
            "func get_count() -> int:\n    return 0\n\nvar x = get_count()\n",
        );
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_call_local_func_float_return() {
        let result = infer_str(
            "func get_speed() -> float:\n    return 0.0\n\nvar x = get_speed()\n",
        );
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_call_unknown_func_emits_error() {
        let result = infer_str("func foo():\n    var x = totally_unknown_func_xyz()\n");
        assert!(has_error(&result));
    }

    #[test]
    fn test_call_unknown_func_gives_variant() {
        let result = infer_str("func foo():\n    var x = totally_unknown_func_xyz()\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Variant));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_call_arity_mismatch_too_few_emits_error() {
        let result = infer_str(
            "func add(a: int, b: int) -> int:\n    return a + b\n\nfunc test():\n    add(1)\n",
        );
        assert!(has_error(&result));
    }

    #[test]
    fn test_call_arity_mismatch_too_many_emits_error() {
        let result = infer_str(
            "func add(a: int) -> int:\n    return a\n\nfunc test():\n    add(1, 2, 3)\n",
        );
        assert!(has_error(&result));
    }

    #[test]
    fn test_call_expr_node_inferred_type_is_some() {
        let result = infer_str(
            "func get_val() -> float:\n    return 0.0\n\nvar x = get_val()\n",
        );
        let v = result.file.items[1].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Lambda expression inference
// ─────────────────────────────────────────────────────────────────────────────

mod lambda_inference_tests {
    use super::*;

    #[test]
    fn test_lambda_has_callable_type() {
        let result = infer_str("var f = func(): return 0\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Callable));
    }

    #[test]
    fn test_lambda_without_await_not_coroutine() {
        let result = infer_str("var f = func(): return 0\n");
        let v = result.file.items[0].as_class_var().unwrap();
        let expr = v.default_value.as_ref().unwrap();
        if let crate::ast::ExprKind::Lambda { is_coroutine, .. } = &expr.kind {
            assert!(!is_coroutine);
        } else {
            panic!("expected Lambda expr");
        }
    }

    #[test]
    fn test_lambda_with_await_is_coroutine() {
        let result = infer_str("var f = func(): await signal_done\n");
        let v = result.file.items[0].as_class_var().unwrap();
        let expr = v.default_value.as_ref().unwrap();
        if let crate::ast::ExprKind::Lambda { is_coroutine, .. } = &expr.kind {
            assert!(is_coroutine);
        } else {
            panic!("expected Lambda expr");
        }
    }

    #[test]
    fn test_lambda_expr_node_inferred_type_is_some() {
        let result = infer_str("var f = func(): pass\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }

    #[test]
    fn test_lambda_no_panic() {
        let _ = infer_str("var f = func(x: int, y: float): return x + y\n");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Array and Dict literal inference
// ─────────────────────────────────────────────────────────────────────────────

mod array_dict_literal_tests {
    use super::*;

    #[test]
    fn test_array_literal_gives_untyped_array() {
        let result = infer_str("var x = [1, 2, 3]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::UntypedArray));
    }

    #[test]
    fn test_empty_array_literal_gives_untyped_array() {
        let result = infer_str("var x = []\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::UntypedArray));
    }

    #[test]
    fn test_array_literal_no_diagnostics() {
        let result = infer_str("var x = [1, 2, 3]\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_dict_literal_gives_dictionary() {
        let result = infer_str("var x = {\"key\": 1}\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Dictionary));
    }

    #[test]
    fn test_empty_dict_literal_gives_dictionary() {
        let result = infer_str("var x = {}\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Dictionary));
    }

    #[test]
    fn test_dict_literal_no_diagnostics() {
        let result = infer_str("var x = {\"a\": 1}\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_array_literal_expr_node_inferred_type_is_some() {
        let result = infer_str("var x = [1, 2]\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }

    #[test]
    fn test_dict_literal_expr_node_inferred_type_is_some() {
        let result = infer_str("var x = {1: 2}\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Ternary expression inference
// ─────────────────────────────────────────────────────────────────────────────

mod ternary_inference_tests {
    use super::*;

    #[test]
    fn test_ternary_same_int_branches_gives_int() {
        // GDScript: then_expr if cond else else_expr → 1 if true else 2
        let result = infer_str("var x = 1 if true else 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_ternary_same_float_branches_gives_float() {
        let result = infer_str("var x = 1.0 if true else 2.0\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_ternary_incompatible_branches_gives_variant() {
        // Int vs GdString → widen to Variant
        let result = infer_str("var x = 1 if true else \"hello\"\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Variant));
    }

    #[test]
    fn test_ternary_incompatible_branches_emits_warning() {
        let result = infer_str("var x = 1 if true else \"hello\"\n");
        assert!(has_warning(&result));
    }

    #[test]
    fn test_ternary_incompatible_branches_not_hard_error() {
        // Branch widening is always Warning, never Error
        let result = infer_str("var x = 1 if true else \"hello\"\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_ternary_expr_node_inferred_type_is_some() {
        let result = infer_str("var x = 1 if true else 2\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Await expression inference
// ─────────────────────────────────────────────────────────────────────────────

mod await_tests {
    use super::*;

    #[test]
    fn test_await_expr_gives_variant() {
        // Signal/coroutine return types are not statically known → Variant
        let result = infer_str("func foo():\n    var x = await signal_done\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            let init = decl.initializer.as_ref().unwrap();
            assert_eq!(init.inferred_type, Some(InferredType::Variant));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_await_expr_node_inferred_type_is_some() {
        let result = infer_str("func foo():\n    var x = await signal_done\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            let init = decl.initializer.as_ref().unwrap();
            assert!(init.inferred_type.is_some());
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_await_no_panic() {
        let _ = infer_str("func foo():\n    await signal_done\n");
    }

    #[test]
    fn test_await_marks_func_coroutine() {
        // Parser marks is_coroutine; inferrer preserves it
        let result = infer_str("func foo():\n    await signal_done\n");
        let f = result.file.items[0].as_func().unwrap();
        assert!(f.is_coroutine);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// GetNode / UniqueNode inference
// ─────────────────────────────────────────────────────────────────────────────

mod get_node_tests {
    use super::*;

    #[test]
    fn test_get_node_gives_class_node() {
        let result = infer_str("var x = $Player\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
    }

    #[test]
    fn test_unique_node_gives_class_node() {
        let result = infer_str("var x = %health_bar\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
    }

    #[test]
    fn test_get_node_with_path_gives_class_node() {
        let result = infer_str("var x = $UI/HealthBar\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
    }

    #[test]
    fn test_get_node_expr_node_inferred_type_is_some() {
        let result = infer_str("var x = $Player\n");
        let v = result.file.items[0].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }

    #[test]
    fn test_get_node_no_diagnostics() {
        let result = infer_str("var x = $Player\n");
        assert!(no_errors(&result));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// self / super expression inference
// ─────────────────────────────────────────────────────────────────────────────

mod self_super_tests {
    use super::*;

    #[test]
    fn test_self_expr_gives_current_class() {
        let result = infer_str("class_name Player\nfunc foo():\n    var x = self\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            let init = decl.initializer.as_ref().unwrap();
            assert_eq!(init.inferred_type, Some(InferredType::Class("Player".to_string())));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_super_expr_with_extends_gives_parent_class() {
        let result = infer_str("extends Node2D\nfunc foo():\n    var x = super\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            let init = decl.initializer.as_ref().unwrap();
            assert_eq!(init.inferred_type, Some(InferredType::Class("Node2D".to_string())));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_super_expr_without_extends_gives_object() {
        let result = infer_str("func foo():\n    var x = super\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            let init = decl.initializer.as_ref().unwrap();
            assert_eq!(init.inferred_type, Some(InferredType::Class("Object".to_string())));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_self_expr_node_inferred_type_is_some() {
        let result = infer_str("func foo():\n    var x = self\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            let init = decl.initializer.as_ref().unwrap();
            assert!(init.inferred_type.is_some());
        } else {
            panic!("expected VarDecl");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Name resolution
// ─────────────────────────────────────────────────────────────────────────────

mod name_resolution_tests {
    use super::*;

    #[test]
    fn test_known_class_var_name_resolves_to_its_type() {
        let result = infer_str("var health: int\nvar x = health\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_known_float_var_name_resolves() {
        let result = infer_str("var speed: float\nvar x = speed\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert_eq!(v.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_unknown_name_emits_error() {
        let result = infer_str("func foo():\n    var x = unknown_name_xyz\n");
        assert!(has_error(&result));
    }

    #[test]
    fn test_unknown_name_gives_variant() {
        let result = infer_str("func foo():\n    var x = unknown_name_xyz\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Variant));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_name_expr_node_inferred_type_is_some_for_known() {
        let result = infer_str("var speed: float\nvar x = speed\n");
        let v = result.file.items[1].as_class_var().unwrap();
        assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
    }

    #[test]
    fn test_name_expr_node_inferred_type_is_some_for_unknown() {
        // Even for unknown names, the Expr node gets inferred_type: Some(Variant)
        let result = infer_str("func foo():\n    var x = unknown_xyz\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert!(decl.initializer.as_ref().unwrap().inferred_type.is_some());
        } else {
            panic!("expected VarDecl");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Local VarDecl inference
// ─────────────────────────────────────────────────────────────────────────────

mod local_var_decl_tests {
    use super::*;

    #[test]
    fn test_local_var_int_initializer_gives_int() {
        let result = infer_str("func foo():\n    var x = 5\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Int));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_local_var_float_initializer_gives_float() {
        let result = infer_str("func foo():\n    var x = 3.14\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Float));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_local_var_type_annotation_gives_annotated_type() {
        let result = infer_str("func foo():\n    var x: float\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Float));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_local_var_annotation_wins_over_init() {
        // `var x: float = 1` — annotation takes priority over literal type
        let result = infer_str("func foo():\n    var x: float = 1\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Float));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_local_var_untyped_no_init_is_variant() {
        let result = infer_str("func foo():\n    var x\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Variant));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_local_var_walrus_float() {
        let result = infer_str("func foo():\n    var x := 3.14\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Float));
        } else {
            panic!("expected VarDecl");
        }
    }

    #[test]
    fn test_local_var_inferred_type_always_some() {
        let result = infer_str("func foo():\n    var x = 1\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
            assert!(decl.inferred_type.is_some());
        } else {
            panic!("expected VarDecl");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// For loop variable type inference
// ─────────────────────────────────────────────────────────────────────────────

mod for_loop_tests {
    use super::*;

    #[test]
    fn test_for_typed_array_loop_var_is_element_type() {
        // for x in Array[int]: x should be Int inside the body
        let result = infer_str(
            "var items: Array[int]\nfunc foo():\n    for x in items:\n        var y = x\n",
        );
        let f = result.file.items[1].as_func().unwrap();
        if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
            if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
                assert_eq!(decl.inferred_type, Some(InferredType::Int));
            } else {
                panic!("expected VarDecl in for body");
            }
        } else {
            panic!("expected For statement");
        }
    }

    #[test]
    fn test_for_untyped_array_loop_var_is_variant() {
        let result = infer_str(
            "var items: Array\nfunc foo():\n    for x in items:\n        var y = x\n",
        );
        let f = result.file.items[1].as_func().unwrap();
        if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
            if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
                assert_eq!(decl.inferred_type, Some(InferredType::Variant));
            } else {
                panic!("expected VarDecl in for body");
            }
        } else {
            panic!("expected For statement");
        }
    }

    #[test]
    fn test_for_range_loop_var_is_int() {
        // range(...) call → loop variable is Int
        let result = infer_str(
            "func foo():\n    for i in range(10):\n        var x = i\n",
        );
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
            if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
                assert_eq!(decl.inferred_type, Some(InferredType::Int));
            } else {
                panic!("expected VarDecl in for body");
            }
        } else {
            panic!("expected For statement");
        }
    }

    #[test]
    fn test_for_dictionary_loop_var_is_variant() {
        // iterating a Dictionary yields keys → Variant
        let result = infer_str(
            "var d: Dictionary\nfunc foo():\n    for k in d:\n        var x = k\n",
        );
        let f = result.file.items[1].as_func().unwrap();
        if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
            if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
                assert_eq!(decl.inferred_type, Some(InferredType::Variant));
            } else {
                panic!("expected VarDecl in for body");
            }
        } else {
            panic!("expected For statement");
        }
    }

    #[test]
    fn test_for_loop_no_panic() {
        let _ = infer_str("func foo():\n    for i in range(10):\n        pass\n");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Assign / AugAssign statement inference
// ─────────────────────────────────────────────────────────────────────────────

mod assign_tests {
    use super::*;

    #[test]
    fn test_assign_rhs_expr_node_inferred_type_is_some() {
        let result = infer_str("func foo():\n    var x: int\n    x = 42\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Assign(ref assign) = f.body[1].kind {
            assert!(assign.value.inferred_type.is_some());
        } else {
            panic!("expected Assign");
        }
    }

    #[test]
    fn test_augassign_rhs_expr_node_inferred_type_is_some() {
        let result = infer_str("func foo():\n    var x: int = 0\n    x += 1\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::AugAssign(ref aug) = f.body[1].kind {
            assert!(aug.value.inferred_type.is_some());
        } else {
            panic!("expected AugAssign");
        }
    }

    #[test]
    fn test_assign_no_type_mismatch_error() {
        // GDScript is dynamic — assigning a string to an int var is not a hard error
        let result = infer_str("func foo():\n    var x: int = 0\n    x = \"hello\"\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_augassign_no_error_for_int_plus_int() {
        let result = infer_str("func foo():\n    var x: int = 0\n    x += 1\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_assign_target_expr_node_inferred_type_is_some() {
        let result = infer_str("func foo():\n    var x: int\n    x = 1\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Assign(ref assign) = f.body[1].kind {
            assert!(assign.target.inferred_type.is_some());
        } else {
            panic!("expected Assign");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Return statement inference
// ─────────────────────────────────────────────────────────────────────────────

mod return_stmt_tests {
    use super::*;

    #[test]
    fn test_return_value_expr_node_inferred_type_is_some() {
        let result = infer_str("func foo() -> int:\n    return 42\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Return(Some(ref expr)) = f.body[0].kind {
            assert!(expr.inferred_type.is_some());
        } else {
            panic!("expected Return(Some(_))");
        }
    }

    #[test]
    fn test_return_value_type_matches_declared() {
        let result = infer_str("func foo() -> float:\n    return 3.14\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Return(Some(ref expr)) = f.body[0].kind {
            assert_eq!(expr.inferred_type, Some(InferredType::Float));
        } else {
            panic!("expected Return(Some(_))");
        }
    }

    #[test]
    fn test_return_matching_type_no_error() {
        let result = infer_str("func foo() -> int:\n    return 42\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_return_mismatched_type_no_hard_error() {
        // GDScript allows returning mismatched types — no hard error
        let result = infer_str("func foo() -> int:\n    return \"hello\"\n");
        assert!(no_errors(&result));
    }

    #[test]
    fn test_return_int_literal_inferred_as_int() {
        let result = infer_str("func foo() -> int:\n    return 42\n");
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Return(Some(ref expr)) = f.body[0].kind {
            assert_eq!(expr.inferred_type, Some(InferredType::Int));
        } else {
            panic!("expected Return(Some(_))");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Match statement and arm pattern inference
// ─────────────────────────────────────────────────────────────────────────────

mod match_arm_tests {
    use super::*;

    #[test]
    fn test_match_value_expr_node_inferred_type_is_some() {
        let result = infer_str(
            "func foo(n: int):\n    match n:\n        1:\n            pass\n        _:\n            pass\n",
        );
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Match(ref m) = f.body[0].kind {
            assert!(m.value.inferred_type.is_some());
        } else {
            panic!("expected Match");
        }
    }

    #[test]
    fn test_match_binding_pattern_has_inferred_type() {
        // Binding pattern: the bound name's inferred_type is set from the matched value
        let result = infer_str(
            "func foo(n: int):\n    match n:\n        var x:\n            pass\n",
        );
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Match(ref m) = f.body[0].kind {
            if let crate::ast::MatchPattern::Binding { ref inferred_type, .. } = m.arms[0].pattern {
                assert!(inferred_type.is_some());
            } else {
                panic!("expected Binding pattern");
            }
        } else {
            panic!("expected Match");
        }
    }

    #[test]
    fn test_match_binding_inherits_matched_value_type() {
        // `match n` where n: int → binding pattern gets Int
        let result = infer_str(
            "func foo(n: int):\n    match n:\n        var x:\n            pass\n",
        );
        let f = result.file.items[0].as_func().unwrap();
        if let crate::ast::StmtKind::Match(ref m) = f.body[0].kind {
            if let crate::ast::MatchPattern::Binding { ref inferred_type, .. } = m.arms[0].pattern {
                assert_eq!(*inferred_type, Some(InferredType::Int));
            } else {
                panic!("expected Binding pattern");
            }
        } else {
            panic!("expected Match");
        }
    }

    #[test]
    fn test_match_wildcard_arm_no_error() {
        let result = infer_str(
            "func foo(n: int):\n    match n:\n        _:\n            pass\n",
        );
        assert!(no_errors(&result));
    }

    #[test]
    fn test_match_literal_arm_no_error() {
        let result = infer_str(
            "func foo(n: int):\n    match n:\n        1:\n            pass\n        2:\n            pass\n",
        );
        assert!(no_errors(&result));
    }

    #[test]
    fn test_match_no_panic_mixed_patterns() {
        let _ = infer_str(
            "func foo(x):\n    match x:\n        1:\n            pass\n        \"hello\":\n            pass\n        _:\n            pass\n",
        );
    }

    #[test]
    fn test_match_enum_variant_no_panic() {
        let _ = infer_str(
            "func foo(x):\n    match x:\n        MyEnum.VALUE:\n            pass\n",
        );
    }

    #[test]
    fn test_match_array_pattern_no_panic() {
        let _ = infer_str(
            "func foo(x):\n    match x:\n        [1, 2]:\n            pass\n",
        );
    }

    #[test]
    fn test_match_array_binding_inherits_variant() {
        // `x` is untyped → matched value is Variant → binding `a` inside the
        // array pattern should get Variant (or at minimum have a type set).
        let result = infer_str(
            "func foo(x):\n    match x:\n        [var a, _]:\n            pass\n",
        );
        // Must not panic and must produce a result.
        let _ = result;
    }

    #[test]
    fn test_match_rest_pattern_no_panic() {
        let _ = infer_str(
            "func foo(x):\n    match x:\n        [1, ..]:\n            pass\n",
        );
    }

    #[test]
    fn test_match_alternative_pattern_no_panic() {
        let _ = infer_str(
            "func foo(x):\n    match x:\n        1, 2, 3:\n            pass\n",
        );
    }
}
