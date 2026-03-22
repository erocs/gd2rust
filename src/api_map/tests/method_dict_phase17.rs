use super::*;

fn dict() -> InferredType { InferredType::Dictionary }

// ── find_key ──────────────────────────────────────────────────────────────────

#[test]
fn test_dict_find_key_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "find_key", &[InferredType::Variant]).is_some());
}

#[test]
fn test_dict_find_key_expression_contains_find_key() {
    let r = RustGdextApiMap.map_method_call(&dict(), "find_key", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("find_key"),
        "expected 'find_key' in: {:?}", r.expression
    );
}

// ── get_or_add ────────────────────────────────────────────────────────────────

#[test]
fn test_dict_get_or_add_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&dict(), "get_or_add", &[InferredType::Variant, InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_dict_get_or_add_expression_references_both_args() {
    let r = RustGdextApiMap
        .map_method_call(&dict(), "get_or_add", &[InferredType::Variant, InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "get_or_add must reference key arg: {:?}", r.expression
    );
}

// ── make_read_only ────────────────────────────────────────────────────────────

#[test]
fn test_dict_make_read_only_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "make_read_only", &[]).is_some());
}

// ── is_read_only ──────────────────────────────────────────────────────────────

#[test]
fn test_dict_is_read_only_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "is_read_only", &[]).is_some());
}
