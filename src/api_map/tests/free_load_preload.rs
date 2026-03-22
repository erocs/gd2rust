use super::*;

// ── load ─────────────────────────────────────────────────────────────────────

#[test]
fn test_load_returns_some() {
    assert!(RustGdextApiMap.map_free_call("load", &[InferredType::GdString]).is_some());
}

#[test]
fn test_load_expression_contains_resource_loader() {
    let r = RustGdextApiMap.map_free_call("load", &[InferredType::GdString]).unwrap();
    assert!(
        r.expression.contains("ResourceLoader"),
        "expected 'ResourceLoader' in load() mapping: {:?}", r.expression
    );
}

#[test]
fn test_load_expression_passes_path_arg() {
    let r = RustGdextApiMap.map_free_call("load", &[InferredType::GdString]).unwrap();
    assert!(
        r.expression.contains("{0}"),
        "expected '{{0}}' path arg in load() mapping: {:?}", r.expression
    );
}

// ── preload ───────────────────────────────────────────────────────────────────

#[test]
fn test_preload_returns_some() {
    assert!(RustGdextApiMap.map_free_call("preload", &[InferredType::GdString]).is_some());
}

#[test]
fn test_preload_expression_contains_resource_loader_or_comment() {
    let r = RustGdextApiMap.map_free_call("preload", &[InferredType::GdString]).unwrap();
    // preload is a compile-time GDScript concept; we map it like load at runtime
    // or emit a comment stub — either is acceptable
    assert!(
        r.expression.contains("ResourceLoader") || r.expression.contains("//") || r.expression.contains("/*"),
        "expected ResourceLoader or comment in preload() mapping: {:?}", r.expression
    );
}
