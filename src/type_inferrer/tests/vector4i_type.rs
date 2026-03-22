use super::*;

// Phase 16: TypeInferrer recognition of Vector4i type.
// InferredType::Vector4i is a new variant added in Phase 16.

// ── Vector4i type hint ─────────────────────────────────────────────────────────

#[test]
fn test_vector4i_type_hint_recognised_no_error() {
    let result = infer_str("var _v: Vector4i = Vector4i()\n");
    assert!(
        no_errors(&result),
        "Vector4i type hint should be recognised, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_vector4i_constructor_infers_vector4i_type() {
    let result = infer_str("var _v: Vector4i = Vector4i(1, 2, 3, 4)\n");
    assert!(
        no_errors(&result),
        "Vector4i constructor should be recognised, errors: {:?}", result.diagnostics
    );
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::Vector4i),
        "Vector4i(...) should infer as Vector4i"
    );
}

#[test]
fn test_vector4i_annotation_without_initializer_no_error() {
    let result = infer_str("var _v: Vector4i\n");
    assert!(
        no_errors(&result),
        "Vector4i annotation without initializer should have no errors: {:?}", result.diagnostics
    );
}

// ── Vector4i in class context ──────────────────────────────────────────────────

#[test]
fn test_vector4i_class_field_annotation_no_error() {
    let result = infer_str(
        "extends Node\nvar position: Vector4i\n"
    );
    assert!(
        no_errors(&result),
        "Vector4i class field should be recognised, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_vector4i_function_param_annotation_no_error() {
    let result = infer_str(
        "extends Node\nfunc test(v: Vector4i) -> void:\n    pass\n"
    );
    assert!(
        no_errors(&result),
        "Vector4i function parameter should be recognised, errors: {:?}", result.diagnostics
    );
}
