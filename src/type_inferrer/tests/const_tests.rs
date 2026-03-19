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
