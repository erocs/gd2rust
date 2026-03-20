use super::*;

fn dict() -> InferredType { InferredType::Dictionary }

#[test]
fn test_dict_has_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "has", &[InferredType::Variant]).is_some());
}

#[test]
fn test_dict_has_maps_to_contains_key() {
    let r = RustGdextApiMap.map_method_call(&dict(), "has", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("contains_key"),
        "expected 'contains_key' in: {:?}", r.expression
    );
}

#[test]
fn test_dict_size_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "size", &[]).is_some());
}

#[test]
fn test_dict_size_maps_to_len() {
    let r = RustGdextApiMap.map_method_call(&dict(), "size", &[]).unwrap();
    assert!(
        r.expression.contains("len"),
        "expected 'len' in: {:?}", r.expression
    );
}

#[test]
fn test_dict_erase_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "erase", &[InferredType::Variant]).is_some());
}

#[test]
fn test_dict_erase_maps_to_remove() {
    let r = RustGdextApiMap.map_method_call(&dict(), "erase", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("remove"),
        "expected 'remove' in: {:?}", r.expression
    );
}

#[test]
fn test_dict_is_empty_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "is_empty", &[]).is_some());
}

#[test]
fn test_dict_clear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "clear", &[]).is_some());
}

#[test]
fn test_dict_keys_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "keys", &[]).is_some());
}

#[test]
fn test_dict_values_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "values", &[]).is_some());
}
