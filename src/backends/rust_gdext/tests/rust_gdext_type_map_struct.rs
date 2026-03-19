use super::*;

#[test]
fn test_rust_gdext_type_map_is_constructible() {
    let _tm = RustGdextTypeMap;
}

#[test]
fn test_rust_gdext_type_map_implements_type_map() {
    // Verify the impl is accessible from the backend module namespace.
    let tm = RustGdextTypeMap;
    let result = tm.map_type(&InferredType::Int);
    assert_eq!(result, "i64");
}

#[test]
fn test_rust_gdext_type_map_usable_as_box_dyn_type_map() {
    let tm: Box<dyn TypeMap> = Box::new(RustGdextTypeMap);
    assert_eq!(tm.map_type(&InferredType::Float), "f64");
}

#[test]
fn test_rust_gdext_type_map_usable_as_ref_dyn_type_map() {
    let tm = RustGdextTypeMap;
    let r: &dyn TypeMap = &tm;
    assert_eq!(r.map_type(&InferredType::Bool), "bool");
}

#[test]
fn test_rust_gdext_type_map_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<RustGdextTypeMap>();
}

#[test]
fn test_rust_gdext_type_map_is_sync() {
    fn assert_sync<T: Sync>() {}
    assert_sync::<RustGdextTypeMap>();
}

#[test]
fn test_rust_gdext_type_map_box_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Box<RustGdextTypeMap>>();
}

#[test]
fn test_rust_gdext_type_map_spot_check_gstring() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::GdString), "GString");
}

#[test]
fn test_rust_gdext_type_map_spot_check_variant() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Variant), "Variant");
}

#[test]
fn test_rust_gdext_type_map_spot_check_class() {
    let ty = InferredType::Class("Node2D".into());
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Node2D>");
}

#[test]
fn test_rust_gdext_type_map_void_returns_none() {
    assert!(RustGdextTypeMap.map_void().is_none());
}

// ── Additional spot checks: every InferredType variant ──────────────────

#[test]
fn test_rust_gdext_type_map_spot_check_string_name() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::StringName), "StringName");
}

#[test]
fn test_rust_gdext_type_map_spot_check_node_path() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::NodePath), "NodePath");
}

#[test]
fn test_rust_gdext_type_map_spot_check_vector2() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2), "Vector2");
}

#[test]
fn test_rust_gdext_type_map_spot_check_vector2i() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2i), "Vector2i");
}

#[test]
fn test_rust_gdext_type_map_spot_check_vector3() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3), "Vector3");
}

#[test]
fn test_rust_gdext_type_map_spot_check_vector3i() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3i), "Vector3i");
}

#[test]
fn test_rust_gdext_type_map_spot_check_vector4() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector4), "Vector4");
}

#[test]
fn test_rust_gdext_type_map_spot_check_color() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Color), "Color");
}

#[test]
fn test_rust_gdext_type_map_spot_check_rect2() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2), "Rect2");
}

#[test]
fn test_rust_gdext_type_map_spot_check_rect2i() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2i), "Rect2i");
}

#[test]
fn test_rust_gdext_type_map_spot_check_transform2d() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform2D), "Transform2D");
}

#[test]
fn test_rust_gdext_type_map_spot_check_transform3d() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform3D), "Transform3D");
}

#[test]
fn test_rust_gdext_type_map_spot_check_basis() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Basis), "Basis");
}

#[test]
fn test_rust_gdext_type_map_spot_check_quaternion() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Quaternion), "Quaternion");
}

#[test]
fn test_rust_gdext_type_map_spot_check_plane() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Plane), "Plane");
}

#[test]
fn test_rust_gdext_type_map_spot_check_aabb() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Aabb), "Aabb");
}

#[test]
fn test_rust_gdext_type_map_spot_check_typed_array_int() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Int));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<i64>");
}

#[test]
fn test_rust_gdext_type_map_spot_check_untyped_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::UntypedArray), "Array<Variant>");
}

#[test]
fn test_rust_gdext_type_map_spot_check_dictionary() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Dictionary), "Dictionary");
}

#[test]
fn test_rust_gdext_type_map_spot_check_packed_byte_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedByteArray), "PackedByteArray");
}

#[test]
fn test_rust_gdext_type_map_spot_check_callable() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Callable), "Callable");
}

#[test]
fn test_rust_gdext_type_map_spot_check_signal() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Signal), "Signal");
}

#[test]
fn test_rust_gdext_type_map_spot_check_optional_class() {
    let ty = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Gd<Node>>");
}

#[test]
fn test_rust_gdext_type_map_spot_check_optional_int() {
    let ty = InferredType::Optional(Box::new(InferredType::Int));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<i64>");
}
