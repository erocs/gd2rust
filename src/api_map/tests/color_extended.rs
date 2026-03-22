use super::*;

fn color() -> InferredType { InferredType::Color }

// Phase 16: Extended Color method mappings.

// ── blend ─────────────────────────────────────────────────────────────────────

#[test]
fn test_color_blend_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "blend", &[color()]).is_some());
}

#[test]
fn test_color_blend_expression_contains_blend() {
    let r = RustGdextApiMap.map_method_call(&color(), "blend", &[color()]).unwrap();
    assert!(
        r.expression.contains("blend"),
        "expected 'blend' in: {:?}", r.expression
    );
}

// ── contrasted ────────────────────────────────────────────────────────────────

#[test]
fn test_color_contrasted_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "contrasted", &[]).is_some());
}

#[test]
fn test_color_contrasted_expression_contains_contrasted() {
    let r = RustGdextApiMap.map_method_call(&color(), "contrasted", &[]).unwrap();
    assert!(
        r.expression.contains("contrasted"),
        "expected 'contrasted' in: {:?}", r.expression
    );
}

// ── get_h ─────────────────────────────────────────────────────────────────────

#[test]
fn test_color_get_h_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "get_h", &[]).is_some());
}

#[test]
fn test_color_get_h_expression_contains_h_component() {
    let r = RustGdextApiMap.map_method_call(&color(), "get_h", &[]).unwrap();
    assert!(
        r.expression.contains(".h"),
        "get_h should access .h component: {:?}", r.expression
    );
}

// ── get_s ─────────────────────────────────────────────────────────────────────

#[test]
fn test_color_get_s_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "get_s", &[]).is_some());
}

#[test]
fn test_color_get_s_expression_contains_s_component() {
    let r = RustGdextApiMap.map_method_call(&color(), "get_s", &[]).unwrap();
    assert!(
        r.expression.contains(".s"),
        "get_s should access .s component: {:?}", r.expression
    );
}

// ── get_v ─────────────────────────────────────────────────────────────────────

#[test]
fn test_color_get_v_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "get_v", &[]).is_some());
}

#[test]
fn test_color_get_v_expression_contains_v_component() {
    let r = RustGdextApiMap.map_method_call(&color(), "get_v", &[]).unwrap();
    assert!(
        r.expression.contains(".v"),
        "get_v should access .v component: {:?}", r.expression
    );
}

// ── to_linear ─────────────────────────────────────────────────────────────────

#[test]
fn test_color_to_linear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "to_linear", &[]).is_some());
}

#[test]
fn test_color_to_linear_expression_contains_to_linear() {
    let r = RustGdextApiMap.map_method_call(&color(), "to_linear", &[]).unwrap();
    assert!(
        r.expression.contains("to_linear") || r.expression.contains("linear"),
        "expected linear conversion in: {:?}", r.expression
    );
}

// ── srgb_to_linear ────────────────────────────────────────────────────────────

#[test]
fn test_color_srgb_to_linear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "srgb_to_linear", &[]).is_some());
}

// ── linear_to_srgb ────────────────────────────────────────────────────────────

#[test]
fn test_color_linear_to_srgb_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "linear_to_srgb", &[]).is_some());
}

// ── to_hsv ────────────────────────────────────────────────────────────────────

#[test]
fn test_color_to_hsv_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "to_hsv", &[]).is_some());
}

#[test]
fn test_color_to_hsv_expression_contains_all_hsv_components() {
    let r = RustGdextApiMap.map_method_call(&color(), "to_hsv", &[]).unwrap();
    assert!(
        r.expression.contains(".h") && r.expression.contains(".s") && r.expression.contains(".v"),
        "to_hsv should reference h, s, v components: {:?}", r.expression
    );
}

// ── is_equal_approx ───────────────────────────────────────────────────────────

#[test]
fn test_color_is_equal_approx_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&color(), "is_equal_approx", &[color()]).is_some()
    );
}

// ── to_abgr32 ─────────────────────────────────────────────────────────────────

#[test]
fn test_color_to_abgr32_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "to_abgr32", &[]).is_some());
}

// ── to_rgba64 ─────────────────────────────────────────────────────────────────

#[test]
fn test_color_to_rgba64_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&color(), "to_rgba64", &[]).is_some());
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_color_extended_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("contrasted",    &[]),
        ("get_h",         &[]),
        ("get_s",         &[]),
        ("get_v",         &[]),
        ("to_linear",     &[]),
        ("to_abgr32",     &[]),
        ("to_rgba64",     &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&color(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Color"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}
