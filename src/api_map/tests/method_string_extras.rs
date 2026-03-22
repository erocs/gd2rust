use super::*;

fn gstr() -> InferredType { InferredType::GdString }
fn int() -> InferredType { InferredType::Int }

// ── get_slice ─────────────────────────────────────────────────────────────────

#[test]
fn test_string_get_slice_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "get_slice", &[gstr(), int()]).is_some());
}

#[test]
fn test_string_get_slice_expression_is_non_empty() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "get_slice", &[gstr(), int()]).unwrap();
    assert!(!r.expression.is_empty(), "get_slice expression must not be empty");
}

// ── get_slicec ────────────────────────────────────────────────────────────────

#[test]
fn test_string_get_slicec_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "get_slicec", &[int(), int()]).is_some());
}

// ── count ─────────────────────────────────────────────────────────────────────

#[test]
fn test_string_count_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "count", &[gstr()]).is_some());
}

#[test]
fn test_string_count_expression_references_arg() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "count", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("{0}") || r.expression.contains("count"),
        "count must reference arg or use count: {:?}", r.expression
    );
}

// ── countn ────────────────────────────────────────────────────────────────────

#[test]
fn test_string_countn_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "countn", &[gstr()]).is_some());
}

// ── rfind ─────────────────────────────────────────────────────────────────────

#[test]
fn test_string_rfind_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "rfind", &[gstr()]).is_some());
}

#[test]
fn test_string_rfind_expression_contains_rfind() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "rfind", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("rfind"),
        "expected 'rfind' in: {:?}", r.expression
    );
}

// ── findn ─────────────────────────────────────────────────────────────────────

#[test]
fn test_string_findn_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "findn", &[gstr()]).is_some());
}

// ── left ──────────────────────────────────────────────────────────────────────

#[test]
fn test_string_left_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "left", &[int()]).is_some());
}

#[test]
fn test_string_left_expression_is_non_empty() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "left", &[int()]).unwrap();
    assert!(!r.expression.is_empty(), "left expression must not be empty");
}

// ── right ─────────────────────────────────────────────────────────────────────

#[test]
fn test_string_right_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "right", &[int()]).is_some());
}

#[test]
fn test_string_right_expression_is_non_empty() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "right", &[int()]).unwrap();
    assert!(!r.expression.is_empty(), "right expression must not be empty");
}

// ── indent ────────────────────────────────────────────────────────────────────

#[test]
fn test_string_indent_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "indent", &[gstr()]).is_some());
}

#[test]
fn test_string_indent_expression_references_arg() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "indent", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("{0}"),
        "indent must reference its arg: {:?}", r.expression
    );
}
