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
