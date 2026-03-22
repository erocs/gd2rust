use super::*;

fn arr() -> InferredType { InferredType::UntypedArray }
fn typed_arr() -> InferredType { InferredType::TypedArray(Box::new(InferredType::Int)) }
fn callable() -> InferredType { InferredType::Callable }

// Phase 16: Array functional method mappings (map, filter, reduce, binary_search, find_last).

// ── map ───────────────────────────────────────────────────────────────────────

#[test]
fn test_array_map_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "map", &[callable()]).is_some());
}

#[test]
fn test_array_map_expression_contains_iter_shared() {
    let r = RustGdextApiMap.map_method_call(&arr(), "map", &[callable()]).unwrap();
    assert!(
        r.expression.contains("iter_shared"),
        "map should use iter_shared; expression: {:?}", r.expression
    );
}

#[test]
fn test_array_map_expression_contains_map() {
    let r = RustGdextApiMap.map_method_call(&arr(), "map", &[callable()]).unwrap();
    assert!(
        r.expression.contains("map"),
        "expression should contain 'map'; expression: {:?}", r.expression
    );
}

// ── filter ────────────────────────────────────────────────────────────────────

#[test]
fn test_array_filter_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "filter", &[callable()]).is_some());
}

#[test]
fn test_array_filter_expression_contains_iter_shared() {
    let r = RustGdextApiMap.map_method_call(&arr(), "filter", &[callable()]).unwrap();
    assert!(
        r.expression.contains("iter_shared"),
        "filter should use iter_shared; expression: {:?}", r.expression
    );
}

#[test]
fn test_array_filter_expression_contains_filter() {
    let r = RustGdextApiMap.map_method_call(&arr(), "filter", &[callable()]).unwrap();
    assert!(
        r.expression.contains("filter"),
        "expression should contain 'filter'; expression: {:?}", r.expression
    );
}

// ── reduce ────────────────────────────────────────────────────────────────────

#[test]
fn test_array_reduce_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "reduce", &[callable(), InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_reduce_expression_contains_fold() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "reduce", &[callable(), InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("fold"),
        "reduce should use fold; expression: {:?}", r.expression
    );
}

#[test]
fn test_array_reduce_expression_passes_initial_accumulator() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "reduce", &[callable(), InferredType::Variant])
        .unwrap();
    // Initial accumulator is arg {1}
    assert!(
        r.expression.contains("{1}"),
        "reduce should pass {{1}} as initial accumulator; expression: {:?}", r.expression
    );
}

// ── binary_search ─────────────────────────────────────────────────────────────

#[test]
fn test_array_binary_search_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "binary_search", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_binary_search_expression_contains_binary_search() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "binary_search", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("binary_search"),
        "expected 'binary_search' in: {:?}", r.expression
    );
}

// ── find_last ─────────────────────────────────────────────────────────────────

#[test]
fn test_array_find_last_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "find_last", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_find_last_expression_contains_rfind() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "find_last", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("rfind"),
        "find_last should map to rfind; expression: {:?}", r.expression
    );
}

// ── TypedArray also dispatches ────────────────────────────────────────────────

#[test]
fn test_typed_array_map_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&typed_arr(), "map", &[callable()]).is_some());
}

// ── unknown method still returns None ────────────────────────────────────────

#[test]
fn test_array_functional_unknown_method_returns_none() {
    assert!(
        RustGdextApiMap.map_method_call(&arr(), "totally_unknown_functional_xyz", &[]).is_none()
    );
}
