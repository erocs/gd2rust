use super::*;

fn arr() -> InferredType { InferredType::UntypedArray }

// ── fill ──────────────────────────────────────────────────────────────────────

#[test]
fn test_array_fill_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "fill", &[InferredType::Variant]).is_some());
}

#[test]
fn test_array_fill_expression_contains_fill() {
    let r = RustGdextApiMap.map_method_call(&arr(), "fill", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("fill"),
        "expected 'fill' in: {:?}", r.expression
    );
}

// ── resize ────────────────────────────────────────────────────────────────────

#[test]
fn test_array_resize_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "resize", &[InferredType::Int]).is_some());
}

#[test]
fn test_array_resize_expression_contains_resize() {
    let r = RustGdextApiMap.map_method_call(&arr(), "resize", &[InferredType::Int]).unwrap();
    assert!(
        r.expression.contains("resize"),
        "expected 'resize' in: {:?}", r.expression
    );
}

// ── rfind ─────────────────────────────────────────────────────────────────────

#[test]
fn test_array_rfind_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "rfind", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_array_rfind_expression_contains_rfind() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "rfind", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("rfind"),
        "expected 'rfind' in: {:?}", r.expression
    );
}

// ── sort_custom ───────────────────────────────────────────────────────────────

#[test]
fn test_array_sort_custom_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&arr(), "sort_custom", &[InferredType::Callable])
            .is_some()
    );
}

#[test]
fn test_array_sort_custom_expression_is_non_empty() {
    let r = RustGdextApiMap
        .map_method_call(&arr(), "sort_custom", &[InferredType::Callable])
        .unwrap();
    assert!(!r.expression.is_empty(), "sort_custom expression must not be empty");
}

// ── make_read_only ────────────────────────────────────────────────────────────

#[test]
fn test_array_make_read_only_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "make_read_only", &[]).is_some());
}

// ── is_read_only ──────────────────────────────────────────────────────────────

#[test]
fn test_array_is_read_only_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&arr(), "is_read_only", &[]).is_some());
}
