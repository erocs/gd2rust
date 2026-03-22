use super::*;

fn regex() -> InferredType { InferredType::Class("RegEx".into()) }
fn gstr() -> InferredType { InferredType::GdString }

// ── compile ───────────────────────────────────────────────────────────────────

#[test]
fn test_regex_compile_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&regex(), "compile", &[gstr()]).is_some());
}

#[test]
fn test_regex_compile_expression_contains_compile() {
    let r = RustGdextApiMap.map_method_call(&regex(), "compile", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("compile"),
        "expected 'compile' in: {:?}", r.expression
    );
}

// ── search ────────────────────────────────────────────────────────────────────

#[test]
fn test_regex_search_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&regex(), "search", &[gstr()]).is_some());
}

#[test]
fn test_regex_search_expression_contains_search() {
    let r = RustGdextApiMap.map_method_call(&regex(), "search", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("search"),
        "expected 'search' in: {:?}", r.expression
    );
}

// ── search_all ───────────────────────────────────────────────────────────────

#[test]
fn test_regex_search_all_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&regex(), "search_all", &[gstr()]).is_some());
}

#[test]
fn test_regex_search_all_expression_contains_search_all() {
    let r = RustGdextApiMap.map_method_call(&regex(), "search_all", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("search_all"),
        "expected 'search_all' in: {:?}", r.expression
    );
}

// ── sub ───────────────────────────────────────────────────────────────────────

#[test]
fn test_regex_sub_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&regex(), "sub", &[gstr(), gstr()]).is_some());
}

#[test]
fn test_regex_sub_expression_contains_sub() {
    let r = RustGdextApiMap.map_method_call(&regex(), "sub", &[gstr(), gstr()]).unwrap();
    assert!(
        r.expression.contains("sub"),
        "expected 'sub' in: {:?}", r.expression
    );
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_regex_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&regex(), "xyzzy_unknown", &[]).is_none());
}
