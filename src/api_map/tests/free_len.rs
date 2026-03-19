use super::*;

#[test]
fn test_len_untyped_array_returns_some() {
    assert!(RustGdextApiMap.map_free_call("len", &[InferredType::UntypedArray]).is_some());
}

#[test]
fn test_len_expression_contains_len_method() {
    let result = RustGdextApiMap.map_free_call("len", &[InferredType::UntypedArray]).unwrap();
    assert!(
        result.expression.contains(".len()"),
        "expected '.len()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_len_typed_array_returns_some() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Int));
    assert!(RustGdextApiMap.map_free_call("len", &[ty]).is_some());
}

#[test]
fn test_len_gstring_returns_some() {
    assert!(RustGdextApiMap.map_free_call("len", &[InferredType::GdString]).is_some());
}

#[test]
fn test_len_no_imports() {
    let result = RustGdextApiMap.map_free_call("len", &[InferredType::UntypedArray]).unwrap();
    assert!(result.required_imports.is_empty());
}
