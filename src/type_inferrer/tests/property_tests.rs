use super::*;

#[test]
fn test_property_with_getter_infers_type() {
    let result = infer_str("var hp: int:\n    get:\n        return 100\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_property_with_getter_no_error() {
    let result = infer_str("var hp: int:\n    get:\n        return 100\n");
    assert!(no_errors(&result), "expected no errors, got: {:?}", result.diagnostics);
}

#[test]
fn test_property_with_setter_infers_type() {
    let result = infer_str("var hp: int:\n    set(val):\n        pass\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_property_with_setter_no_error() {
    let result = infer_str("var hp: int:\n    set(val):\n        pass\n");
    assert!(no_errors(&result), "expected no errors, got: {:?}", result.diagnostics);
}

#[test]
fn test_property_getter_and_setter_no_error() {
    let result = infer_str(
        "var hp: int:\n    get:\n        return 100\n    set(val):\n        pass\n"
    );
    assert!(no_errors(&result), "expected no errors, got: {:?}", result.diagnostics);
}
