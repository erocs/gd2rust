use super::*;

fn arr() -> InferredType { InferredType::UntypedArray }
fn typed_arr() -> InferredType { InferredType::TypedArray(Box::new(InferredType::Int)) }

// ── duplicate ─────────────────────────────────────────────────────────────────

#[test]
fn test_array_duplicate_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "duplicate", &[]).is_some());
}

#[test]
fn test_array_duplicate_expression_contains_duplicate() {
    let r = RustGdextApiMap.map_method_call(&arr(), "duplicate", &[]).unwrap();
    assert!(
        r.expression.contains("duplicate"),
        "expected 'duplicate' in: {:?}", r.expression
    );
}

// ── insert ────────────────────────────────────────────────────────────────────

#[test]
fn test_array_insert_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "insert", &[InferredType::Int, InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_insert_expression_contains_insert() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "insert", &[InferredType::Int, InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("insert"),
        "expected 'insert' in: {:?}", r.expression
    );
}

#[test]
fn test_array_insert_passes_index_and_value_args() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "insert", &[InferredType::Int, InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{1}"),
        "expected {{0}} and {{1}} in: {:?}", r.expression
    );
}

// ── remove_at ─────────────────────────────────────────────────────────────────

#[test]
fn test_array_remove_at_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "remove_at", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_array_remove_at_expression_contains_remove() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "remove_at", &[InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("remove"),
        "expected 'remove' in: {:?}", r.expression
    );
}

// ── find ──────────────────────────────────────────────────────────────────────

#[test]
fn test_array_find_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "find", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_find_expression_contains_find() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "find", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("find"),
        "expected 'find' in: {:?}", r.expression
    );
}

// ── count ─────────────────────────────────────────────────────────────────────

#[test]
fn test_array_count_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "count", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_count_expression_contains_count() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "count", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("count"),
        "expected 'count' in: {:?}", r.expression
    );
}

// ── shuffle ───────────────────────────────────────────────────────────────────

#[test]
fn test_array_shuffle_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "shuffle", &[]).is_some());
}

#[test]
fn test_array_shuffle_expression_contains_shuffle() {
    let r = RustGdextApiMap.map_method_call(&arr(), "shuffle", &[]).unwrap();
    assert!(
        r.expression.contains("shuffle"),
        "expected 'shuffle' in: {:?}", r.expression
    );
}

// ── pick_random ───────────────────────────────────────────────────────────────

#[test]
fn test_array_pick_random_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "pick_random", &[]).is_some());
}

#[test]
fn test_array_pick_random_expression_contains_pick_random() {
    let r = RustGdextApiMap.map_method_call(&arr(), "pick_random", &[]).unwrap();
    assert!(
        r.expression.contains("pick_random"),
        "expected 'pick_random' in: {:?}", r.expression
    );
}

// ── min ───────────────────────────────────────────────────────────────────────

#[test]
fn test_array_min_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "min", &[]).is_some());
}

#[test]
fn test_array_min_expression_contains_min() {
    let r = RustGdextApiMap.map_method_call(&arr(), "min", &[]).unwrap();
    assert!(
        r.expression.contains("min"),
        "expected 'min' in: {:?}", r.expression
    );
}

// ── max ───────────────────────────────────────────────────────────────────────

#[test]
fn test_array_max_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "max", &[]).is_some());
}

#[test]
fn test_array_max_expression_contains_max() {
    let r = RustGdextApiMap.map_method_call(&arr(), "max", &[]).unwrap();
    assert!(
        r.expression.contains("max"),
        "expected 'max' in: {:?}", r.expression
    );
}

// ── any ───────────────────────────────────────────────────────────────────────

#[test]
fn test_array_any_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "any", &[InferredType::Callable])
            .is_some()
    );
}

#[test]
fn test_array_any_expression_contains_any() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "any", &[InferredType::Callable])
        .unwrap();
    assert!(
        r.expression.contains("any"),
        "expected 'any' in: {:?}", r.expression
    );
}

// ── all ───────────────────────────────────────────────────────────────────────

#[test]
fn test_array_all_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "all", &[InferredType::Callable])
            .is_some()
    );
}

#[test]
fn test_array_all_expression_contains_all() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "all", &[InferredType::Callable])
        .unwrap();
    assert!(
        r.expression.contains("all"),
        "expected 'all' in: {:?}", r.expression
    );
}

// ── assign ────────────────────────────────────────────────────────────────────

#[test]
fn test_array_assign_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "assign", &[InferredType::UntypedArray])
            .is_some()
    );
}

#[test]
fn test_array_assign_expression_contains_assign() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "assign", &[InferredType::UntypedArray])
        .unwrap();
    assert!(
        r.expression.contains("assign"),
        "expected 'assign' in: {:?}", r.expression
    );
}

// ── TypedArray also dispatches ────────────────────────────────────────────────

#[test]
fn test_typed_array_duplicate_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&typed_arr(), "duplicate", &[]).is_some());
}

#[test]
fn test_typed_array_shuffle_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&typed_arr(), "shuffle", &[]).is_some());
}

#[test]
fn test_typed_array_find_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&typed_arr(), "find", &[InferredType::Int])
            .is_some()
    );
}
