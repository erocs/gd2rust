use super::*;

#[test]
fn test_callable_maps_to_callable() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Callable), "Callable");
}

#[test]
fn test_signal_maps_to_signal() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Signal), "Signal");
}

#[test]
fn test_variant_maps_to_variant() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Variant), "Variant");
}

#[test]
fn test_void_maps_to_empty_string() {
    // Void → "" from map_type; map_void() then converts "" → None
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Void), "");
}

// ── B. Rid (resource ID) ──────────────────────────────────────────────────
#[test]
fn test_rid_maps_to_rid() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rid), "Rid");
}
