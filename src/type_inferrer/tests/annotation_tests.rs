use super::*;

#[test]
fn test_int_annotation() {
    let result = infer_str("var health: int = 100\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_float_annotation() {
    let result = infer_str("var speed: float = 5.0\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

#[test]
fn test_bool_annotation() {
    let result = infer_str("var active: bool\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

#[test]
fn test_string_annotation() {
    let result = infer_str("var name: String\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::GdString));
}

#[test]
fn test_string_name_annotation() {
    let result = infer_str("var tag: StringName\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::StringName));
}

#[test]
fn test_node_path_annotation() {
    let result = infer_str("var path: NodePath\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::NodePath));
}

#[test]
fn test_vector2_annotation() {
    let result = infer_str("var pos: Vector2\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector2));
}

#[test]
fn test_vector3_annotation() {
    let result = infer_str("var pos: Vector3\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector3));
}

#[test]
fn test_color_annotation() {
    let result = infer_str("var tint: Color\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Color));
}

#[test]
fn test_variant_annotation() {
    let result = infer_str("var x: Variant\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Variant));
}

#[test]
fn test_dictionary_annotation() {
    let result = infer_str("var data: Dictionary\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Dictionary));
}

#[test]
fn test_callable_annotation() {
    let result = infer_str("var cb: Callable\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Callable));
}

#[test]
fn test_signal_type_annotation() {
    let result = infer_str("var sig: Signal\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Signal));
}

#[test]
fn test_known_annotation_no_diagnostics() {
    let result = infer_str("var x: int\n");
    assert!(result.diagnostics.is_empty());
}

#[test]
fn test_annotation_overrides_literal_type() {
    // explicit annotation wins over inferred literal type
    let result = infer_str("var x: float = 1\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}
