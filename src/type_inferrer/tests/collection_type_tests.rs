use super::*;

#[test]
fn test_typed_array_int() {
    let result = infer_str("var items: Array[int]\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::TypedArray(Box::new(InferredType::Int)))
    );
}

#[test]
fn test_typed_array_float() {
    let result = infer_str("var vals: Array[float]\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::TypedArray(Box::new(InferredType::Float)))
    );
}

#[test]
fn test_typed_array_string() {
    let result = infer_str("var names: Array[String]\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::TypedArray(Box::new(InferredType::GdString)))
    );
}

#[test]
fn test_typed_array_bool() {
    let result = infer_str("var flags: Array[bool]\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::TypedArray(Box::new(InferredType::Bool)))
    );
}

#[test]
fn test_typed_array_class() {
    let result = infer_str("var enemies: Array[Node]\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::TypedArray(Box::new(InferredType::Class("Node".to_string()))))
    );
}

#[test]
fn test_untyped_array() {
    let result = infer_str("var items: Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::UntypedArray));
}

#[test]
fn test_packed_byte_array() {
    let result = infer_str("var buf: PackedByteArray\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedByteArray));
}

#[test]
fn test_packed_int32_array() {
    let result = infer_str("var ints: PackedInt32Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedInt32Array));
}

#[test]
fn test_packed_int64_array() {
    let result = infer_str("var ints: PackedInt64Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedInt64Array));
}

#[test]
fn test_packed_float32_array() {
    let result = infer_str("var fs: PackedFloat32Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedFloat32Array));
}

#[test]
fn test_packed_float64_array() {
    let result = infer_str("var fs: PackedFloat64Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedFloat64Array));
}

#[test]
fn test_packed_string_array() {
    let result = infer_str("var strs: PackedStringArray\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedStringArray));
}

#[test]
fn test_packed_vector2_array() {
    let result = infer_str("var vecs: PackedVector2Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedVector2Array));
}

#[test]
fn test_packed_vector3_array() {
    let result = infer_str("var vecs: PackedVector3Array\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedVector3Array));
}

#[test]
fn test_packed_color_array() {
    let result = infer_str("var colors: PackedColorArray\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::PackedColorArray));
}
