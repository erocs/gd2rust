use super::*;

#[test]
fn test_class_node2d_maps_to_gd_node2d() {
    let ty = InferredType::Class("Node2D".into());
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Node2D>");
}

#[test]
fn test_class_characterbody2d_maps_to_gd() {
    let ty = InferredType::Class("CharacterBody2D".into());
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<CharacterBody2D>");
}

#[test]
fn test_class_label_maps_to_gd_label() {
    let ty = InferredType::Class("Label".into());
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Label>");
}

#[test]
fn test_class_node_maps_to_gd_node() {
    let ty = InferredType::Class("Node".into());
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Node>");
}

#[test]
fn test_optional_class_node2d_maps_to_option_gd() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Node2D".into())));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Gd<Node2D>>");
}

#[test]
fn test_optional_class_label_maps_to_option_gd() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Label".into())));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Gd<Label>>");
}

#[test]
fn test_optional_int_maps_to_option_i64() {
    let ty = InferredType::Optional(Box::new(InferredType::Int));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<i64>");
}

#[test]
fn test_optional_gstring_maps_to_option_gstring() {
    let ty = InferredType::Optional(Box::new(InferredType::GdString));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<GString>");
}

#[test]
fn test_optional_variant_maps_to_option_variant() {
    let ty = InferredType::Optional(Box::new(InferredType::Variant));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Variant>");
}
