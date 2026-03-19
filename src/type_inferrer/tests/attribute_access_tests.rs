use super::*;

#[test]
fn test_known_attribute_via_registry() {
    // Node2D.position → Vector2 via ClassRegistry
    let result = infer_str("var node: Node2D\nvar pos = node.position\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector2));
}

#[test]
fn test_unknown_attribute_gives_variant() {
    let result = infer_str("var a: Node\nvar x = a.nonexistent_member_xyz\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Variant));
}

#[test]
fn test_unknown_attribute_emits_warning() {
    let result = infer_str("var a: Node\nvar x = a.nonexistent_member_xyz\n");
    assert!(has_warning(&result));
}

#[test]
fn test_unknown_attribute_not_hard_error() {
    // Unknown member is Warning, not Error
    let result = infer_str("var a: Node\nvar x = a.nonexistent_member_xyz\n");
    assert!(!has_error(&result));
}

#[test]
fn test_attribute_expr_node_inferred_type_is_some() {
    let result = infer_str("var a: Node\nvar x = a.nonexistent_xyz\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
}
