use super::*;

fn arr() -> InferredType { InferredType::UntypedArray }

#[test]
fn test_array_append_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "append", &[InferredType::Variant]).is_some());
}

#[test]
fn test_array_append_maps_to_push() {
    let r = RustGdextApiMap.map_method_call(&arr(), "append", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("push"),
        "expected 'push' in: {:?}", r.expression
    );
}

#[test]
fn test_array_push_back_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "push_back", &[InferredType::Variant]).is_some());
}

#[test]
fn test_array_push_back_maps_to_push() {
    let r = RustGdextApiMap.map_method_call(&arr(), "push_back", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("push"),
        "expected 'push' in: {:?}", r.expression
    );
}

#[test]
fn test_array_pop_back_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "pop_back", &[]).is_some());
}

#[test]
fn test_array_pop_back_maps_to_pop() {
    let r = RustGdextApiMap.map_method_call(&arr(), "pop_back", &[]).unwrap();
    assert!(
        r.expression.contains("pop"),
        "expected 'pop' in: {:?}", r.expression
    );
}

#[test]
fn test_array_size_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "size", &[]).is_some());
}

#[test]
fn test_array_size_maps_to_len() {
    let r = RustGdextApiMap.map_method_call(&arr(), "size", &[]).unwrap();
    assert!(
        r.expression.contains("len"),
        "expected 'len' in: {:?}", r.expression
    );
}

#[test]
fn test_array_is_empty_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "is_empty", &[]).is_some());
}

#[test]
fn test_array_has_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "has", &[InferredType::Variant]).is_some());
}

#[test]
fn test_array_has_maps_to_contains() {
    let r = RustGdextApiMap.map_method_call(&arr(), "has", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("contains"),
        "expected 'contains' in: {:?}", r.expression
    );
}

#[test]
fn test_array_sort_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "sort", &[]).is_some());
}

#[test]
fn test_array_clear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "clear", &[]).is_some());
}
