use super::*;

#[test]
fn test_deg_to_rad_returns_some() {
    assert!(RustGdextApiMap.map_free_call("deg_to_rad", &[InferredType::Float]).is_some());
}

#[test]
fn test_deg_to_rad_expression_contains_to_radians() {
    let result = RustGdextApiMap.map_free_call("deg_to_rad", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".to_radians()"),
        "expected '.to_radians()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_rad_to_deg_returns_some() {
    assert!(RustGdextApiMap.map_free_call("rad_to_deg", &[InferredType::Float]).is_some());
}

#[test]
fn test_rad_to_deg_expression_contains_to_degrees() {
    let result = RustGdextApiMap.map_free_call("rad_to_deg", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".to_degrees()"),
        "expected '.to_degrees()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_sign_returns_some() {
    assert!(RustGdextApiMap.map_free_call("sign", &[InferredType::Float]).is_some());
}

#[test]
fn test_sign_expression_contains_signum() {
    let result = RustGdextApiMap.map_free_call("sign", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".signum()"),
        "expected '.signum()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_is_nan_returns_some() {
    assert!(RustGdextApiMap.map_free_call("is_nan", &[InferredType::Float]).is_some());
}

#[test]
fn test_is_nan_expression_contains_is_nan() {
    let result = RustGdextApiMap.map_free_call("is_nan", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".is_nan()"),
        "expected '.is_nan()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_lerp_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "lerp",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_lerp_expression_contains_multiplication() {
    // lerp(a, b, t) → {a} + ({b} - {a}) * {t}
    let result = RustGdextApiMap.map_free_call(
        "lerp",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains("*"),
        "expected '*' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_snapped_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "snapped",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_snapped_expression_contains_round() {
    // snapped(x, step) → ({x} / {step}).round() * {step}
    let result = RustGdextApiMap.map_free_call(
        "snapped",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".round()"),
        "expected '.round()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_wrapi_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "wrapi",
        &[InferredType::Int, InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_wrapi_expression_contains_rem_euclid() {
    let result = RustGdextApiMap.map_free_call(
        "wrapi",
        &[InferredType::Int, InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("rem_euclid"),
        "expected 'rem_euclid' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_wrapf_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "wrapf",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_wrapf_expression_contains_rem_euclid() {
    let result = RustGdextApiMap.map_free_call(
        "wrapf",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains("rem_euclid"),
        "expected 'rem_euclid' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_misc_have_no_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("is_nan",      &[InferredType::Float]),
        ("sign",        &[InferredType::Float]),
        ("deg_to_rad",  &[InferredType::Float]),
        ("rad_to_deg",  &[InferredType::Float]),
        ("lerp",        &[InferredType::Float, InferredType::Float, InferredType::Float]),
        ("snapped",     &[InferredType::Float, InferredType::Float]),
        ("wrapi",       &[InferredType::Int, InferredType::Int, InferredType::Int]),
        ("wrapf",       &[InferredType::Float, InferredType::Float, InferredType::Float]),
    ];
    for (name, args) in cases {
        let result = RustGdextApiMap
            .map_free_call(name, args)
            .unwrap_or_else(|| panic!("{name} should return Some"));
        assert!(result.required_imports.is_empty(), "{name} should have no imports");
    }
}
