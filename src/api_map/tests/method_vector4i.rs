use super::*;

fn v4i() -> InferredType { InferredType::Vector4i }

// Phase 16: Vector4i method mappings.
// InferredType::Vector4i is a new variant added in Phase 16.

// ── abs ───────────────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v4i(), "abs", &[]).is_some());
}

#[test]
fn test_vector4i_abs_expression_contains_abs() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "abs", &[]).unwrap();
    assert!(
        r.expression.contains("abs"),
        "expected 'abs' in: {:?}", r.expression
    );
}

// ── clamp ─────────────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_clamp_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&v4i(), "clamp", &[v4i(), v4i()]).is_some()
    );
}

#[test]
fn test_vector4i_clamp_expression_contains_clamp() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "clamp", &[v4i(), v4i()]).unwrap();
    assert!(
        r.expression.contains("clamp"),
        "expected 'clamp' in: {:?}", r.expression
    );
}

// ── length_squared ────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_length_squared_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v4i(), "length_squared", &[]).is_some());
}

#[test]
fn test_vector4i_length_squared_expression_contains_length_squared() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "length_squared", &[]).unwrap();
    assert!(
        r.expression.contains("length_squared"),
        "expected 'length_squared' in: {:?}", r.expression
    );
}

// ── max_axis_index ────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_max_axis_index_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v4i(), "max_axis_index", &[]).is_some());
}

#[test]
fn test_vector4i_max_axis_index_expression_contains_max_axis_index() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "max_axis_index", &[]).unwrap();
    assert!(
        r.expression.contains("max_axis_index"),
        "expected 'max_axis_index' in: {:?}", r.expression
    );
}

// ── min_axis_index ────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_min_axis_index_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v4i(), "min_axis_index", &[]).is_some());
}

#[test]
fn test_vector4i_min_axis_index_expression_contains_min_axis_index() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "min_axis_index", &[]).unwrap();
    assert!(
        r.expression.contains("min_axis_index"),
        "expected 'min_axis_index' in: {:?}", r.expression
    );
}

// ── sign ──────────────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_sign_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v4i(), "sign", &[]).is_some());
}

#[test]
fn test_vector4i_sign_expression_contains_sign() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "sign", &[]).unwrap();
    assert!(
        r.expression.contains("sign"),
        "expected 'sign' in: {:?}", r.expression
    );
}

// ── snapped ───────────────────────────────────────────────────────────────────

#[test]
fn test_vector4i_snapped_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v4i(), "snapped", &[v4i()]).is_some());
}

#[test]
fn test_vector4i_snapped_expression_contains_snapped() {
    let r = RustGdextApiMap.map_method_call(&v4i(), "snapped", &[v4i()]).unwrap();
    assert!(
        r.expression.contains("snapped"),
        "expected 'snapped' in: {:?}", r.expression
    );
}

// ── {self} substitution ───────────────────────────────────────────────────────

#[test]
fn test_vector4i_method_uses_self_substitution_placeholder() {
    // Vector4i is a value type — must use {self} placeholder, not self.base()
    let r = RustGdextApiMap.map_method_call(&v4i(), "abs", &[]).unwrap();
    assert!(
        r.expression.contains("{self}"),
        "Vector4i method must use '{{self}}' placeholder: {:?}", r.expression
    );
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_vector4i_unknown_method_returns_none() {
    assert!(
        RustGdextApiMap.map_method_call(&v4i(), "totally_unknown_xyz", &[]).is_none()
    );
}
