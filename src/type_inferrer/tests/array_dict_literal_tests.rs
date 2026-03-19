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
