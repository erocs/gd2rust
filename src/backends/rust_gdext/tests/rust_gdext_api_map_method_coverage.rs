use super::*;

// ── Vector method coverage tests ──────────────────────────────────────────────

#[test]
fn test_vector2_normalized_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::Vector2, "normalized", &[]).is_some());
}

#[test]
fn test_vector3_normalized_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::Vector3, "normalized", &[]).is_some());
}

#[test]
fn test_vector2_dot_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::Vector2, "dot", &[InferredType::Vector2]).is_some());
}

// ── Array method coverage tests ────────────────────────────────────────────────

#[test]
fn test_array_append_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::UntypedArray, "append", &[InferredType::Variant]).is_some());
}

#[test]
fn test_array_size_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::UntypedArray, "size", &[]).is_some());
}

// ── Dictionary method coverage tests ──────────────────────────────────────────

#[test]
fn test_dict_has_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::Dictionary, "has", &[InferredType::Variant]).is_some());
}

#[test]
fn test_dict_size_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::Dictionary, "size", &[]).is_some());
}

// ── GString method coverage tests ─────────────────────────────────────────────

#[test]
fn test_string_to_lower_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::GdString, "to_lower", &[]).is_some());
}

#[test]
fn test_string_length_is_covered() {
    assert!(RustGdextApiMap.map_method_call(&InferredType::GdString, "length", &[]).is_some());
}
