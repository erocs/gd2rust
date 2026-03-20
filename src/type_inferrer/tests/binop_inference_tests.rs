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

// ── Phase 5 tests: Is/IsNot/In/NotIn/Pow/As ───────────────────────────────────

#[test]
fn test_is_operator_gives_bool() {
    let result = infer_extends("Node", "func check(n: Node) -> bool:\n    return n is Node\n");
    assert!(no_errors(&result), "expected no errors: {:?}", result.diagnostics);
}

#[test]
fn test_in_operator_gives_bool() {
    let result = infer_str("var arr: Array\nvar x = 5 in arr\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

#[test]
fn test_not_in_operator_gives_bool() {
    let result = infer_str("var arr: Array\nvar x = 5 not in arr\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

#[test]
fn test_pow_int_int_gives_int() {
    let result = infer_str("var x = 2 ** 3\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_pow_float_float_gives_float() {
    let result = infer_str("var x = 2.0 ** 3.0\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}
