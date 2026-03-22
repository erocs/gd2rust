use super::*;

// ── absf ──────────────────────────────────────────────────────────────────────

#[test]
fn test_absf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("absf", &[InferredType::Float]).is_some());
}

#[test]
fn test_absf_expression_contains_abs() {
    let r = RustGdextApiMap.map_free_call("absf", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".abs()"), "expected '.abs()' in: {:?}", r.expression);
}

// ── absi ──────────────────────────────────────────────────────────────────────

#[test]
fn test_absi_returns_some() {
    assert!(RustGdextApiMap.map_free_call("absi", &[InferredType::Int]).is_some());
}

#[test]
fn test_absi_expression_contains_abs() {
    let r = RustGdextApiMap.map_free_call("absi", &[InferredType::Int]).unwrap();
    assert!(r.expression.contains(".abs()"), "expected '.abs()' in: {:?}", r.expression);
}

// ── ceilf ─────────────────────────────────────────────────────────────────────

#[test]
fn test_ceilf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("ceilf", &[InferredType::Float]).is_some());
}

#[test]
fn test_ceilf_expression_contains_ceil() {
    let r = RustGdextApiMap.map_free_call("ceilf", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".ceil()"), "expected '.ceil()' in: {:?}", r.expression);
}

// ── ceili ─────────────────────────────────────────────────────────────────────

#[test]
fn test_ceili_returns_some() {
    assert!(RustGdextApiMap.map_free_call("ceili", &[InferredType::Float]).is_some());
}

#[test]
fn test_ceili_expression_contains_ceil_and_int_cast() {
    let r = RustGdextApiMap.map_free_call("ceili", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".ceil()") && r.expression.contains("as i64"),
        "expected ceil+i64 cast in: {:?}", r.expression
    );
}

// ── floorf ────────────────────────────────────────────────────────────────────

#[test]
fn test_floorf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("floorf", &[InferredType::Float]).is_some());
}

#[test]
fn test_floorf_expression_contains_floor() {
    let r = RustGdextApiMap.map_free_call("floorf", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".floor()"), "expected '.floor()' in: {:?}", r.expression);
}

// ── floori ────────────────────────────────────────────────────────────────────

#[test]
fn test_floori_returns_some() {
    assert!(RustGdextApiMap.map_free_call("floori", &[InferredType::Float]).is_some());
}

#[test]
fn test_floori_expression_contains_floor_and_int_cast() {
    let r = RustGdextApiMap.map_free_call("floori", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".floor()") && r.expression.contains("as i64"),
        "expected floor+i64 cast in: {:?}", r.expression
    );
}

// ── roundf ────────────────────────────────────────────────────────────────────

#[test]
fn test_roundf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("roundf", &[InferredType::Float]).is_some());
}

#[test]
fn test_roundf_expression_contains_round() {
    let r = RustGdextApiMap.map_free_call("roundf", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".round()"), "expected '.round()' in: {:?}", r.expression);
}

// ── roundi ────────────────────────────────────────────────────────────────────

#[test]
fn test_roundi_returns_some() {
    assert!(RustGdextApiMap.map_free_call("roundi", &[InferredType::Float]).is_some());
}

#[test]
fn test_roundi_expression_contains_round_and_int_cast() {
    let r = RustGdextApiMap.map_free_call("roundi", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains(".round()") && r.expression.contains("as i64"),
        "expected round+i64 cast in: {:?}", r.expression
    );
}

// ── clampf ────────────────────────────────────────────────────────────────────

#[test]
fn test_clampf_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("clampf", &[InferredType::Float, InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_clampf_expression_contains_clamp() {
    let r = RustGdextApiMap
        .map_free_call("clampf", &[InferredType::Float, InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(r.expression.contains(".clamp("), "expected '.clamp(' in: {:?}", r.expression);
}

// ── clampi ────────────────────────────────────────────────────────────────────

#[test]
fn test_clampi_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("clampi", &[InferredType::Int, InferredType::Int, InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_clampi_expression_contains_clamp() {
    let r = RustGdextApiMap
        .map_free_call("clampi", &[InferredType::Int, InferredType::Int, InferredType::Int])
        .unwrap();
    assert!(r.expression.contains(".clamp("), "expected '.clamp(' in: {:?}", r.expression);
}

// ── minf ──────────────────────────────────────────────────────────────────────

#[test]
fn test_minf_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("minf", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_minf_expression_contains_min() {
    let r = RustGdextApiMap
        .map_free_call("minf", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(r.expression.contains(".min("), "expected '.min(' in: {:?}", r.expression);
}

// ── mini ──────────────────────────────────────────────────────────────────────

#[test]
fn test_mini_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("mini", &[InferredType::Int, InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_mini_expression_contains_min() {
    let r = RustGdextApiMap
        .map_free_call("mini", &[InferredType::Int, InferredType::Int])
        .unwrap();
    assert!(r.expression.contains(".min("), "expected '.min(' in: {:?}", r.expression);
}

// ── maxf ──────────────────────────────────────────────────────────────────────

#[test]
fn test_maxf_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("maxf", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_maxf_expression_contains_max() {
    let r = RustGdextApiMap
        .map_free_call("maxf", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(r.expression.contains(".max("), "expected '.max(' in: {:?}", r.expression);
}

// ── maxi ──────────────────────────────────────────────────────────────────────

#[test]
fn test_maxi_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("maxi", &[InferredType::Int, InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_maxi_expression_contains_max() {
    let r = RustGdextApiMap
        .map_free_call("maxi", &[InferredType::Int, InferredType::Int])
        .unwrap();
    assert!(r.expression.contains(".max("), "expected '.max(' in: {:?}", r.expression);
}

// ── signf ─────────────────────────────────────────────────────────────────────

#[test]
fn test_signf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("signf", &[InferredType::Float]).is_some());
}

#[test]
fn test_signf_expression_contains_signum() {
    let r = RustGdextApiMap.map_free_call("signf", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".signum()"), "expected '.signum()' in: {:?}", r.expression);
}

// ── signi ─────────────────────────────────────────────────────────────────────

#[test]
fn test_signi_returns_some() {
    assert!(RustGdextApiMap.map_free_call("signi", &[InferredType::Int]).is_some());
}

#[test]
fn test_signi_expression_contains_signum() {
    let r = RustGdextApiMap.map_free_call("signi", &[InferredType::Int]).unwrap();
    assert!(r.expression.contains(".signum()"), "expected '.signum()' in: {:?}", r.expression);
}

// ── snappedf ──────────────────────────────────────────────────────────────────

#[test]
fn test_snappedf_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("snappedf", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_snappedf_expression_contains_round() {
    let r = RustGdextApiMap
        .map_free_call("snappedf", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(r.expression.contains(".round()"), "expected '.round()' in: {:?}", r.expression);
}

// ── snappedi ──────────────────────────────────────────────────────────────────

#[test]
fn test_snappedi_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("snappedi", &[InferredType::Float, InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_snappedi_expression_contains_round_and_int_cast() {
    let r = RustGdextApiMap
        .map_free_call("snappedi", &[InferredType::Float, InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains(".round()") && r.expression.contains("as i64"),
        "expected round+i64 cast in: {:?}", r.expression
    );
}

// ── lerpf ─────────────────────────────────────────────────────────────────────

#[test]
fn test_lerpf_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("lerpf", &[InferredType::Float, InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_lerpf_expression_contains_multiplication() {
    let r = RustGdextApiMap
        .map_free_call("lerpf", &[InferredType::Float, InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(r.expression.contains('*'), "expected '*' in: {:?}", r.expression);
}

// ── no spurious imports ───────────────────────────────────────────────────────

#[test]
fn test_scalar_typed_variants_have_no_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("absf",     &[InferredType::Float]),
        ("absi",     &[InferredType::Int]),
        ("ceilf",    &[InferredType::Float]),
        ("ceili",    &[InferredType::Float]),
        ("floorf",   &[InferredType::Float]),
        ("floori",   &[InferredType::Float]),
        ("roundf",   &[InferredType::Float]),
        ("roundi",   &[InferredType::Float]),
        ("signf",    &[InferredType::Float]),
        ("signi",    &[InferredType::Int]),
        ("lerpf",    &[InferredType::Float, InferredType::Float, InferredType::Float]),
        ("snappedf", &[InferredType::Float, InferredType::Float]),
        ("snappedi", &[InferredType::Float, InferredType::Int]),
        ("clampf",   &[InferredType::Float, InferredType::Float, InferredType::Float]),
        ("clampi",   &[InferredType::Int, InferredType::Int, InferredType::Int]),
        ("minf",     &[InferredType::Float, InferredType::Float]),
        ("mini",     &[InferredType::Int, InferredType::Int]),
        ("maxf",     &[InferredType::Float, InferredType::Float]),
        ("maxi",     &[InferredType::Int, InferredType::Int]),
    ];
    for (name, args) in cases {
        let r = RustGdextApiMap
            .map_free_call(name, args)
            .unwrap_or_else(|| panic!("{name} must be mapped"));
        assert!(r.required_imports.is_empty(), "{name} should have no imports");
    }
}
