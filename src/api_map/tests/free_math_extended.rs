use super::*;

// ── asin ──────────────────────────────────────────────────────────────────────

#[test]
fn test_asin_returns_some() {
    assert!(RustGdextApiMap.map_free_call("asin", &[InferredType::Float]).is_some());
}

#[test]
fn test_asin_expression_contains_asin_method() {
    let r = RustGdextApiMap.map_free_call("asin", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".asin()"),
        "expected '.asin()' in: {:?}", r.expression
    );
}

// ── acos ──────────────────────────────────────────────────────────────────────

#[test]
fn test_acos_returns_some() {
    assert!(RustGdextApiMap.map_free_call("acos", &[InferredType::Float]).is_some());
}

#[test]
fn test_acos_expression_contains_acos_method() {
    let r = RustGdextApiMap.map_free_call("acos", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".acos()"),
        "expected '.acos()' in: {:?}", r.expression
    );
}

// ── atan ──────────────────────────────────────────────────────────────────────

#[test]
fn test_atan_returns_some() {
    assert!(RustGdextApiMap.map_free_call("atan", &[InferredType::Float]).is_some());
}

#[test]
fn test_atan_expression_contains_atan_method() {
    let r = RustGdextApiMap.map_free_call("atan", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".atan()"),
        "expected '.atan()' in: {:?}", r.expression
    );
}

// ── log ───────────────────────────────────────────────────────────────────────

#[test]
fn test_log_returns_some() {
    assert!(RustGdextApiMap.map_free_call("log", &[InferredType::Float]).is_some());
}

#[test]
fn test_log_expression_contains_ln_method() {
    // GDScript log() is the natural logarithm — maps to Rust .ln()
    let r = RustGdextApiMap.map_free_call("log", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".ln()"),
        "expected '.ln()' (natural log) in: {:?}", r.expression
    );
}

// ── exp ───────────────────────────────────────────────────────────────────────

#[test]
fn test_exp_returns_some() {
    assert!(RustGdextApiMap.map_free_call("exp", &[InferredType::Float]).is_some());
}

#[test]
fn test_exp_expression_contains_exp_method() {
    let r = RustGdextApiMap.map_free_call("exp", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".exp()"),
        "expected '.exp()' in: {:?}", r.expression
    );
}

// ── is_inf ────────────────────────────────────────────────────────────────────

#[test]
fn test_is_inf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("is_inf", &[InferredType::Float]).is_some());
}

#[test]
fn test_is_inf_expression_contains_is_infinite() {
    let r = RustGdextApiMap.map_free_call("is_inf", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains("is_infinite") || r.expression.contains("is_inf"),
        "expected infinite check in: {:?}", r.expression
    );
}

// ── fmod ──────────────────────────────────────────────────────────────────────

#[test]
fn test_fmod_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("fmod", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_fmod_expression_contains_modulo_operator() {
    let r = RustGdextApiMap
        .map_free_call("fmod", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains('%') || r.expression.contains("rem"),
        "expected modulo or rem in: {:?}", r.expression
    );
}

// ── fposmod ───────────────────────────────────────────────────────────────────

#[test]
fn test_fposmod_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("fposmod", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_fposmod_expression_contains_rem_euclid() {
    // fposmod always returns a positive result — maps to .rem_euclid()
    let r = RustGdextApiMap
        .map_free_call("fposmod", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("rem_euclid"),
        "expected 'rem_euclid' in: {:?}", r.expression
    );
}

// ── inverse_lerp ──────────────────────────────────────────────────────────────

#[test]
fn test_inverse_lerp_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call(
                "inverse_lerp",
                &[InferredType::Float, InferredType::Float, InferredType::Float]
            )
            .is_some()
    );
}

#[test]
fn test_inverse_lerp_expression_references_three_args() {
    let r = RustGdextApiMap
        .map_free_call(
            "inverse_lerp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        )
        .unwrap();
    // inverse_lerp(from, to, weight) = (weight - from) / (to - from)
    // expression must reference all three arg placeholders
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{1}") && r.expression.contains("{2}"),
        "expected {{0}}, {{1}}, {{2}} in: {:?}", r.expression
    );
}

// ── is_equal_approx ───────────────────────────────────────────────────────────

#[test]
fn test_is_equal_approx_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call(
                "is_equal_approx",
                &[InferredType::Float, InferredType::Float]
            )
            .is_some()
    );
}

#[test]
fn test_is_equal_approx_expression_uses_epsilon_comparison() {
    let r = RustGdextApiMap
        .map_free_call("is_equal_approx", &[InferredType::Float, InferredType::Float])
        .unwrap();
    // Must subtract and compare with an epsilon or abs
    assert!(
        r.expression.contains("abs") || r.expression.contains("EPSILON") || r.expression.contains("approx"),
        "expected epsilon comparison in: {:?}", r.expression
    );
}

// ── is_zero_approx ────────────────────────────────────────────────────────────

#[test]
fn test_is_zero_approx_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("is_zero_approx", &[InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_is_zero_approx_expression_uses_abs_comparison() {
    let r = RustGdextApiMap
        .map_free_call("is_zero_approx", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("abs") || r.expression.contains("EPSILON"),
        "expected abs/epsilon check in: {:?}", r.expression
    );
}

// ── no imports for basic trig/math ────────────────────────────────────────────

#[test]
fn test_extended_math_functions_have_no_imports() {
    for name in ["asin", "acos", "atan", "log", "exp", "is_inf"] {
        let r = RustGdextApiMap
            .map_free_call(name, &[InferredType::Float])
            .unwrap_or_else(|| panic!("{name} should return Some"));
        assert!(r.required_imports.is_empty(), "{name} should have no imports");
    }
}

#[test]
fn test_fmod_has_no_imports() {
    let r = RustGdextApiMap
        .map_free_call("fmod", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(r.required_imports.is_empty(), "fmod should have no imports");
}

#[test]
fn test_inverse_lerp_has_no_imports() {
    let r = RustGdextApiMap
        .map_free_call(
            "inverse_lerp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        )
        .unwrap();
    assert!(r.required_imports.is_empty(), "inverse_lerp should have no imports");
}
