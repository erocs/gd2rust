use super::*;

#[test]
fn test_typed_array_subscript_gives_element_type() {
    let result = infer_str("var arr: Array[int]\nvar x = arr[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_typed_array_string_subscript_gives_gdstring() {
    let result = infer_str("var arr: Array[String]\nvar x = arr[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::GdString));
}

#[test]
fn test_untyped_array_subscript_gives_variant() {
    let result = infer_str("var arr: Array\nvar x = arr[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Variant));
}

#[test]
fn test_dictionary_subscript_gives_variant() {
    let result = infer_str("var d: Dictionary\nvar x = d[\"key\"]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Variant));
}

#[test]
fn test_packed_byte_array_subscript_gives_int() {
    let result = infer_str("var buf: PackedByteArray\nvar x = buf[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_packed_float32_array_subscript_gives_float() {
    let result = infer_str("var fs: PackedFloat32Array\nvar x = fs[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

#[test]
fn test_packed_string_array_subscript_gives_gdstring() {
    let result = infer_str("var strs: PackedStringArray\nvar x = strs[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::GdString));
}

#[test]
fn test_packed_vector2_array_subscript_gives_vector2() {
    let result = infer_str("var vecs: PackedVector2Array\nvar x = vecs[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector2));
}

#[test]
fn test_packed_vector3_array_subscript_gives_vector3() {
    let result = infer_str("var vecs: PackedVector3Array\nvar x = vecs[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector3));
}

#[test]
fn test_packed_color_array_subscript_gives_color() {
    let result = infer_str("var colors: PackedColorArray\nvar x = colors[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Color));
}

#[test]
fn test_subscript_expr_node_inferred_type_is_some() {
    let result = infer_str("var arr: Array\nvar x = arr[0]\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
}
