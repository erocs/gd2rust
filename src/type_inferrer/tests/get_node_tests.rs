use super::*;

#[test]
fn test_get_node_gives_class_node() {
    let result = infer_str("var x = $Player\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_unique_node_gives_class_node() {
    let result = infer_str("var x = %health_bar\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_get_node_with_path_gives_class_node() {
    let result = infer_str("var x = $UI/HealthBar\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_get_node_expr_node_inferred_type_is_some() {
    let result = infer_str("var x = $Player\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
}

#[test]
fn test_get_node_no_diagnostics() {
    let result = infer_str("var x = $Player\n");
    assert!(no_errors(&result));
}
