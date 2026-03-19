use super::*;

#[test]
fn test_map_class_node2d() {
    assert_eq!(RustGdextTypeMap.map_class("Node2D"), "Gd<Node2D>");
}

#[test]
fn test_map_class_characterbody2d() {
    assert_eq!(RustGdextTypeMap.map_class("CharacterBody2D"), "Gd<CharacterBody2D>");
}

#[test]
fn test_map_class_matches_map_type_class() {
    let name = "Sprite2D";
    let via_method = RustGdextTypeMap.map_class(name);
    let via_type = RustGdextTypeMap.map_type(&InferredType::Class(name.into()));
    assert_eq!(via_method, via_type);
}

#[test]
fn test_map_optional_class_label() {
    let inner = InferredType::Class("Label".into());
    assert_eq!(RustGdextTypeMap.map_optional(&inner), "Option<Gd<Label>>");
}

#[test]
fn test_map_optional_int() {
    assert_eq!(RustGdextTypeMap.map_optional(&InferredType::Int), "Option<i64>");
}

#[test]
fn test_map_optional_matches_map_type_optional() {
    let inner = InferredType::Float;
    let via_method = RustGdextTypeMap.map_optional(&inner);
    let via_type = RustGdextTypeMap.map_type(&InferredType::Optional(Box::new(inner)));
    assert_eq!(via_method, via_type);
}

#[test]
fn test_map_variant_returns_variant() {
    assert_eq!(RustGdextTypeMap.map_variant(), "Variant");
}

#[test]
fn test_map_variant_matches_map_type_variant() {
    let via_method = RustGdextTypeMap.map_variant();
    let via_type = RustGdextTypeMap.map_type(&InferredType::Variant);
    assert_eq!(via_method, via_type);
}

#[test]
fn test_map_typed_array_int() {
    assert_eq!(RustGdextTypeMap.map_typed_array(&InferredType::Int), "Array<i64>");
}

#[test]
fn test_map_typed_array_class() {
    let elem = InferredType::Class("Node".into());
    assert_eq!(RustGdextTypeMap.map_typed_array(&elem), "Array<Gd<Node>>");
}

#[test]
fn test_map_typed_array_matches_map_type_typed_array() {
    let elem = InferredType::Bool;
    let via_method = RustGdextTypeMap.map_typed_array(&elem);
    let via_type = RustGdextTypeMap.map_type(&InferredType::TypedArray(Box::new(elem)));
    assert_eq!(via_method, via_type);
}
