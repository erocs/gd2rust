use super::*;

fn packed_byte() -> InferredType { InferredType::PackedByteArray }
fn packed_int32() -> InferredType { InferredType::PackedInt32Array }
fn packed_int64() -> InferredType { InferredType::PackedInt64Array }
fn packed_float32() -> InferredType { InferredType::PackedFloat32Array }
fn packed_float64() -> InferredType { InferredType::PackedFloat64Array }
fn packed_string() -> InferredType { InferredType::PackedStringArray }
fn packed_vector2() -> InferredType { InferredType::PackedVector2Array }
fn packed_vector3() -> InferredType { InferredType::PackedVector3Array }
fn packed_color() -> InferredType { InferredType::PackedColorArray }

// ── PackedByteArray: append / push_back → push ───────────────────────────────

#[test]
fn test_packed_byte_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "append", &[InferredType::Int]).is_some());
}

#[test]
fn test_packed_byte_append_maps_to_push() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "append", &[InferredType::Int]).unwrap();
    assert!(r.expression.contains("push"), "expected 'push' in: {:?}", r.expression);
}

#[test]
fn test_packed_byte_push_back_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "push_back", &[InferredType::Int]).is_some());
}

#[test]
fn test_packed_byte_push_back_maps_to_push() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "push_back", &[InferredType::Int]).unwrap();
    assert!(r.expression.contains("push"), "expected 'push' in: {:?}", r.expression);
}

// ── PackedByteArray: pop_back → pop ─────────────────────────────────────────

#[test]
fn test_packed_byte_pop_back_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "pop_back", &[]).is_some());
}

#[test]
fn test_packed_byte_pop_back_maps_to_pop() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "pop_back", &[]).unwrap();
    assert!(r.expression.contains("pop"), "expected 'pop' in: {:?}", r.expression);
}

// ── PackedByteArray: size → len ─────────────────────────────────────────────

#[test]
fn test_packed_byte_size_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "size", &[]).is_some());
}

#[test]
fn test_packed_byte_size_maps_to_len() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "size", &[]).unwrap();
    assert!(r.expression.contains("len"), "expected 'len' in: {:?}", r.expression);
}

// ── PackedByteArray: is_empty, has → contains, clear, sort, reverse ─────────

#[test]
fn test_packed_byte_is_empty_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "is_empty", &[]).is_some());
}

#[test]
fn test_packed_byte_is_empty_expression_contains_is_empty() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "is_empty", &[]).unwrap();
    assert!(r.expression.contains("is_empty"), "expected 'is_empty' in: {:?}", r.expression);
}

#[test]
fn test_packed_byte_has_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "has", &[InferredType::Int]).is_some());
}

#[test]
fn test_packed_byte_has_maps_to_contains() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "has", &[InferredType::Int]).unwrap();
    assert!(r.expression.contains("contains"), "expected 'contains' in: {:?}", r.expression);
}

#[test]
fn test_packed_byte_clear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "clear", &[]).is_some());
}

#[test]
fn test_packed_byte_sort_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "sort", &[]).is_some());
}

#[test]
fn test_packed_byte_reverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "reverse", &[]).is_some());
}

// ── PackedByteArray extras ───────────────────────────────────────────────────

#[test]
fn test_packed_byte_get_string_from_utf8_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "get_string_from_utf8", &[]).is_some());
}

#[test]
fn test_packed_byte_get_string_from_utf8_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "get_string_from_utf8", &[]).unwrap();
    assert!(
        r.expression.contains("get_string_from_utf8"),
        "expected 'get_string_from_utf8' in: {:?}", r.expression
    );
}

#[test]
fn test_packed_byte_compress_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_byte(), "compress", &[InferredType::Int]).is_some());
}

#[test]
fn test_packed_byte_compress_expression_contains_compress() {
    let r = RustGdextApiMap.map_method_call(&packed_byte(), "compress", &[InferredType::Int]).unwrap();
    assert!(r.expression.contains("compress"), "expected 'compress' in: {:?}", r.expression);
}

#[test]
fn test_packed_byte_decompress_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &packed_byte(),
        "decompress",
        &[InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_packed_byte_decompress_expression_contains_decompress() {
    let r = RustGdextApiMap.map_method_call(
        &packed_byte(),
        "decompress",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(r.expression.contains("decompress"), "expected 'decompress' in: {:?}", r.expression);
}

// ── All 9 types respond to append ────────────────────────────────────────────

#[test]
fn test_packed_int32_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_int32(), "append", &[InferredType::Int]).is_some());
}

#[test]
fn test_packed_int64_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_int64(), "append", &[InferredType::Int]).is_some());
}

#[test]
fn test_packed_float32_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_float32(), "append", &[InferredType::Float]).is_some());
}

#[test]
fn test_packed_float64_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_float64(), "append", &[InferredType::Float]).is_some());
}

#[test]
fn test_packed_string_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_string(), "append", &[InferredType::GdString]).is_some());
}

#[test]
fn test_packed_vector2_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_vector2(), "append", &[InferredType::Vector2]).is_some());
}

#[test]
fn test_packed_vector3_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_vector3(), "append", &[InferredType::Vector3]).is_some());
}

#[test]
fn test_packed_color_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_color(), "append", &[InferredType::Color]).is_some());
}

// ── Spot-check size → len on other types ─────────────────────────────────────

#[test]
fn test_packed_string_size_maps_to_len() {
    let r = RustGdextApiMap.map_method_call(&packed_string(), "size", &[]).unwrap();
    assert!(r.expression.contains("len"), "expected 'len' in: {:?}", r.expression);
}

#[test]
fn test_packed_int32_size_maps_to_len() {
    let r = RustGdextApiMap.map_method_call(&packed_int32(), "size", &[]).unwrap();
    assert!(r.expression.contains("len"), "expected 'len' in: {:?}", r.expression);
}

// ── Spot-check other common methods on other types ───────────────────────────

#[test]
fn test_packed_vector3_sort_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_vector3(), "sort", &[]).is_some());
}

#[test]
fn test_packed_color_is_empty_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_color(), "is_empty", &[]).is_some());
}

#[test]
fn test_packed_float32_clear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_float32(), "clear", &[]).is_some());
}

#[test]
fn test_packed_vector2_reverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&packed_vector2(), "reverse", &[]).is_some());
}

// ── Extras only on PackedByteArray, not on others ────────────────────────────

#[test]
fn test_packed_string_does_not_respond_to_get_string_from_utf8() {
    // get_string_from_utf8 is a PackedByteArray-only method
    assert!(
        RustGdextApiMap.map_method_call(&packed_string(), "get_string_from_utf8", &[]).is_none(),
        "PackedStringArray must not respond to get_string_from_utf8"
    );
}
