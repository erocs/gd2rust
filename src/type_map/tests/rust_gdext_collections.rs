use super::*;

#[test]
fn test_typed_array_int_maps_to_array_i64() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Int));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<i64>");
}

#[test]
fn test_typed_array_float_maps_to_array_f64() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Float));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<f64>");
}

#[test]
fn test_typed_array_bool_maps_to_array_bool() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Bool));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<bool>");
}

#[test]
fn test_typed_array_gstring_maps_to_array_gstring() {
    let ty = InferredType::TypedArray(Box::new(InferredType::GdString));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<GString>");
}

#[test]
fn test_typed_array_class_maps_to_array_gd() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Class("Node2D".into())));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<Gd<Node2D>>");
}

#[test]
fn test_typed_array_variant_maps_to_array_variant() {
    let ty = InferredType::TypedArray(Box::new(InferredType::Variant));
    assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<Variant>");
}

#[test]
fn test_nested_typed_array_maps_correctly() {
    // Array<Array<i64>>
    let inner = InferredType::TypedArray(Box::new(InferredType::Int));
    let outer = InferredType::TypedArray(Box::new(inner));
    assert_eq!(RustGdextTypeMap.map_type(&outer), "Array<Array<i64>>");
}

#[test]
fn test_untyped_array_maps_to_array_variant() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::UntypedArray), "Array<Variant>");
}

#[test]
fn test_dictionary_maps_to_dictionary() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Dictionary), "Dictionary");
}

#[test]
fn test_packed_byte_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedByteArray), "PackedByteArray");
}

#[test]
fn test_packed_int32_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedInt32Array), "PackedInt32Array");
}

#[test]
fn test_packed_int64_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedInt64Array), "PackedInt64Array");
}

#[test]
fn test_packed_float32_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedFloat32Array), "PackedFloat32Array");
}

#[test]
fn test_packed_float64_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedFloat64Array), "PackedFloat64Array");
}

#[test]
fn test_packed_string_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedStringArray), "PackedStringArray");
}

#[test]
fn test_packed_vector2_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedVector2Array), "PackedVector2Array");
}

#[test]
fn test_packed_vector3_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedVector3Array), "PackedVector3Array");
}

#[test]
fn test_packed_color_array() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedColorArray), "PackedColorArray");
}
