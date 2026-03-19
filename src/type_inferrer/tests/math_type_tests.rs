use super::*;

#[test]
fn test_vector2i_annotation() {
    let result = infer_str("var pos: Vector2i\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector2i));
}

#[test]
fn test_vector3i_annotation() {
    let result = infer_str("var pos: Vector3i\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector3i));
}

#[test]
fn test_vector4_annotation() {
    let result = infer_str("var pos: Vector4\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Vector4));
}

#[test]
fn test_rect2_annotation() {
    let result = infer_str("var r: Rect2\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Rect2));
}

#[test]
fn test_rect2i_annotation() {
    let result = infer_str("var r: Rect2i\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Rect2i));
}

#[test]
fn test_transform2d_annotation() {
    let result = infer_str("var t: Transform2D\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Transform2D));
}

#[test]
fn test_transform3d_annotation() {
    let result = infer_str("var t: Transform3D\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Transform3D));
}

#[test]
fn test_basis_annotation() {
    let result = infer_str("var b: Basis\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Basis));
}

#[test]
fn test_quaternion_annotation() {
    let result = infer_str("var q: Quaternion\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Quaternion));
}

#[test]
fn test_plane_annotation() {
    let result = infer_str("var p: Plane\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Plane));
}

#[test]
fn test_aabb_annotation() {
    let result = infer_str("var box: AABB\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Aabb));
}
