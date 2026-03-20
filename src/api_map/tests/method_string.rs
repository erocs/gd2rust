use super::*;

fn gstr() -> InferredType { InferredType::GdString }

#[test]
fn test_string_to_lower_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "to_lower", &[]).is_some());
}

#[test]
fn test_string_to_lower_contains_to_lower() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "to_lower", &[]).unwrap();
    assert!(
        r.expression.contains("to_lower"),
        "expected 'to_lower' in: {:?}", r.expression
    );
}

#[test]
fn test_string_to_upper_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "to_upper", &[]).is_some());
}

#[test]
fn test_string_length_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "length", &[]).is_some());
}

#[test]
fn test_string_length_maps_to_len() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "length", &[]).unwrap();
    assert!(
        r.expression.contains("len"),
        "expected 'len' in: {:?}", r.expression
    );
}

#[test]
fn test_string_contains_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "contains", &[gstr()]).is_some());
}

#[test]
fn test_string_begins_with_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "begins_with", &[gstr()]).is_some());
}

#[test]
fn test_string_ends_with_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "ends_with", &[gstr()]).is_some());
}

#[test]
fn test_string_strip_edges_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "strip_edges", &[]).is_some());
}
