use super::*;

fn color() -> InferredType {
    InferredType::Color
}

// ── lerp ──────────────────────────────────────────────────────────────────────

#[test]
fn test_color_lerp_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&color(), "lerp", &[InferredType::Color, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_color_lerp_expression_contains_lerp() {
    let r = RustGdextApiMap
        .map_method_call(&color(), "lerp", &[InferredType::Color, InferredType::Float])
        .unwrap();
    assert!(r.expression.contains("lerp"), "expected 'lerp' in: {:?}", r.expression);
}

#[test]
fn test_color_lerp_uses_self_substitution() {
    let r = RustGdextApiMap
        .map_method_call(&color(), "lerp", &[InferredType::Color, InferredType::Float])
        .unwrap();
    // Color is a value type — must use {self}, not self.base()
    assert!(
        !r.expression.contains("self.base()"),
        "Color.lerp must not use self.base(): {:?}", r.expression
    );
}

// ── lightened ─────────────────────────────────────────────────────────────────

#[test]
fn test_color_lightened_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&color(), "lightened", &[InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_color_lightened_expression_contains_lightened() {
    let r = RustGdextApiMap
        .map_method_call(&color(), "lightened", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("lightened"),
        "expected 'lightened' in: {:?}", r.expression
    );
}

// ── darkened ──────────────────────────────────────────────────────────────────

#[test]
fn test_color_darkened_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&color(), "darkened", &[InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_color_darkened_expression_contains_darkened() {
    let r = RustGdextApiMap
        .map_method_call(&color(), "darkened", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("darkened"),
        "expected 'darkened' in: {:?}", r.expression
    );
}

// ── inverted ──────────────────────────────────────────────────────────────────

#[test]
fn test_color_inverted_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "inverted", &[]).is_some());
}

#[test]
fn test_color_inverted_expression_contains_inverted() {
    let r = RustGdextApiMap.map_method_call(&color(), "inverted", &[]).unwrap();
    assert!(
        r.expression.contains("inverted"),
        "expected 'inverted' in: {:?}", r.expression
    );
}

// ── to_html ───────────────────────────────────────────────────────────────────

#[test]
fn test_color_to_html_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&color(), "to_html", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_color_to_html_expression_contains_to_html() {
    let r = RustGdextApiMap
        .map_method_call(&color(), "to_html", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("to_html"),
        "expected 'to_html' in: {:?}", r.expression
    );
}

// ── to_rgba32 ─────────────────────────────────────────────────────────────────

#[test]
fn test_color_to_rgba32_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "to_rgba32", &[]).is_some());
}

#[test]
fn test_color_to_rgba32_expression_contains_to_rgba32() {
    let r = RustGdextApiMap.map_method_call(&color(), "to_rgba32", &[]).unwrap();
    assert!(
        r.expression.contains("to_rgba32"),
        "expected 'to_rgba32' in: {:?}", r.expression
    );
}

// ── clamp ─────────────────────────────────────────────────────────────────────

#[test]
fn test_color_clamp_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&color(), "clamp", &[InferredType::Color, InferredType::Color])
            .is_some()
    );
}

#[test]
fn test_color_clamp_expression_contains_clamp() {
    let r = RustGdextApiMap
        .map_method_call(&color(), "clamp", &[InferredType::Color, InferredType::Color])
        .unwrap();
    assert!(
        r.expression.contains("clamp"),
        "expected 'clamp' in: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_color_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("lightened", &[InferredType::Float]),
        ("darkened",  &[InferredType::Float]),
        ("inverted",  &[]),
        ("to_rgba32", &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&color(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Color"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_color_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&color(), "totally_unknown_xyz", &[]).is_none());
}
