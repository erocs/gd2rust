use super::*;

fn obj() -> InferredType { InferredType::Class("SomeObject".into()) }

// Note: these tests apply to user-defined classes that are NOT Node subclasses.
// For general Object methods, we check that the expression is reasonable.

#[test]
fn test_object_has_method_returns_some_for_unknown_class() {
    // Any class should support has_method via the Object API
    assert!(RustGdextApiMap.map_method_call(&obj(), "has_method", &[InferredType::GdString]).is_some());
}

#[test]
fn test_object_has_method_contains_has_method() {
    let r = RustGdextApiMap.map_method_call(&obj(), "has_method", &[InferredType::GdString]).unwrap();
    assert!(
        r.expression.contains("has_method"),
        "expected 'has_method' in: {:?}", r.expression
    );
}

#[test]
fn test_object_set_returns_some_for_unknown_class() {
    assert!(RustGdextApiMap.map_method_call(
        &obj(), "set", &[InferredType::GdString, InferredType::Variant]
    ).is_some());
}

#[test]
fn test_object_get_returns_some_for_unknown_class() {
    assert!(RustGdextApiMap.map_method_call(
        &obj(), "get", &[InferredType::GdString]
    ).is_some());
}
