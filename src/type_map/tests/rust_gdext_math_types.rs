use super::*;

#[test]
fn test_vector2_maps_to_vector2() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2), "Vector2");
}

#[test]
fn test_vector2i_maps_to_vector2i() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2i), "Vector2i");
}

#[test]
fn test_vector3_maps_to_vector3() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3), "Vector3");
}

#[test]
fn test_vector3i_maps_to_vector3i() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3i), "Vector3i");
}

#[test]
fn test_vector4_maps_to_vector4() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector4), "Vector4");
}

#[test]
fn test_color_maps_to_color() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Color), "Color");
}

#[test]
fn test_rect2_maps_to_rect2() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2), "Rect2");
}

#[test]
fn test_rect2i_maps_to_rect2i() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2i), "Rect2i");
}

#[test]
fn test_transform2d_maps_to_transform2d() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform2D), "Transform2D");
}

#[test]
fn test_transform3d_maps_to_transform3d() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform3D), "Transform3D");
}

#[test]
fn test_basis_maps_to_basis() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Basis), "Basis");
}

#[test]
fn test_quaternion_maps_to_quaternion() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Quaternion), "Quaternion");
}

#[test]
fn test_plane_maps_to_plane() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Plane), "Plane");
}

#[test]
fn test_aabb_maps_to_aabb() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Aabb), "Aabb");
}

// ── A. Projection (missing from original tests) ──────────────────────────
#[test]
fn test_projection_maps_to_projection() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Projection), "Projection");
}
