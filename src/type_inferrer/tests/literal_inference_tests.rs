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
