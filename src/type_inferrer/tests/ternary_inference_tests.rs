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
