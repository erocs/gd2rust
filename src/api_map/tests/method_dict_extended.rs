use super::*;

fn dict() -> InferredType {
    InferredType::Dictionary
}

// ── duplicate ─────────────────────────────────────────────────────────────────

#[test]
fn test_dict_duplicate_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&dict(), "duplicate", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_dict_duplicate_expression_contains_duplicate() {
    let r = RustGdextApiMap
        .map_method_call(&dict(), "duplicate", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("duplicate"),
        "expected 'duplicate' in: {:?}", r.expression
    );
}

#[test]
fn test_dict_duplicate_passes_bool_arg() {
    let r = RustGdextApiMap
        .map_method_call(&dict(), "duplicate", &[InferredType::Bool])
        .unwrap();
    // The expression must reference the first argument (deep flag)
    assert!(
        r.expression.contains("{0}"),
        "duplicate must pass the deep flag arg: {:?}", r.expression
    );
}

// ── has_all ───────────────────────────────────────────────────────────────────

#[test]
fn test_dict_has_all_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&dict(), "has_all", &[InferredType::UntypedArray])
            .is_some()
    );
}

#[test]
fn test_dict_has_all_expression_contains_has_all_or_contains_all() {
    let r = RustGdextApiMap
        .map_method_call(&dict(), "has_all", &[InferredType::UntypedArray])
        .unwrap();
    assert!(
        r.expression.contains("has_all") || r.expression.contains("contains_all"),
        "expected 'has_all' or 'contains_all' in: {:?}", r.expression
    );
}

#[test]
fn test_dict_has_all_passes_arg() {
    let r = RustGdextApiMap
        .map_method_call(&dict(), "has_all", &[InferredType::UntypedArray])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "has_all must pass the keys arg: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_dict_extended_methods_have_no_imports() {
    let r = RustGdextApiMap
        .map_method_call(&dict(), "has_all", &[InferredType::UntypedArray])
        .unwrap_or_else(|| panic!("has_all must be mapped"));
    assert!(r.required_imports.is_empty(), "has_all should have no imports");
}

// ── does not regress existing dict methods ────────────────────────────────────

#[test]
fn test_dict_has_still_works() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "has", &[InferredType::Variant]).is_some());
}

#[test]
fn test_dict_keys_still_works() {
    assert!(RustGdextApiMap.map_method_call(&dict(), "keys", &[]).is_some());
}
