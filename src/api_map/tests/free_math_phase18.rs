use super::*;

// ── sinh ──────────────────────────────────────────────────────────────────────

#[test]
fn test_sinh_returns_some() {
    assert!(RustGdextApiMap.map_free_call("sinh", &[InferredType::Float]).is_some());
}

#[test]
fn test_sinh_expression_contains_sinh() {
    let r = RustGdextApiMap.map_free_call("sinh", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".sinh()"), "expected '.sinh()' in: {:?}", r.expression);
}

// ── cosh ──────────────────────────────────────────────────────────────────────

#[test]
fn test_cosh_returns_some() {
    assert!(RustGdextApiMap.map_free_call("cosh", &[InferredType::Float]).is_some());
}

#[test]
fn test_cosh_expression_contains_cosh() {
    let r = RustGdextApiMap.map_free_call("cosh", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".cosh()"), "expected '.cosh()' in: {:?}", r.expression);
}

// ── tanh ──────────────────────────────────────────────────────────────────────

#[test]
fn test_tanh_returns_some() {
    assert!(RustGdextApiMap.map_free_call("tanh", &[InferredType::Float]).is_some());
}

#[test]
fn test_tanh_expression_contains_tanh() {
    let r = RustGdextApiMap.map_free_call("tanh", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains(".tanh()"), "expected '.tanh()' in: {:?}", r.expression);
}

// ── angle_difference ──────────────────────────────────────────────────────────

#[test]
fn test_angle_difference_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("angle_difference", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_angle_difference_expression_references_both_args() {
    let r = RustGdextApiMap
        .map_free_call("angle_difference", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{1}"),
        "angle_difference must reference both args: {:?}", r.expression
    );
}

// ── is_finite ─────────────────────────────────────────────────────────────────

#[test]
fn test_is_finite_returns_some() {
    assert!(RustGdextApiMap.map_free_call("is_finite", &[InferredType::Float]).is_some());
}

#[test]
fn test_is_finite_expression_contains_is_finite() {
    let r = RustGdextApiMap.map_free_call("is_finite", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains("is_finite"), "expected 'is_finite' in: {:?}", r.expression);
}

// ── bezier_derivative ─────────────────────────────────────────────────────────

#[test]
fn test_bezier_derivative_returns_some() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    assert!(RustGdextApiMap.map_free_call("bezier_derivative", &args).is_some());
}

#[test]
fn test_bezier_derivative_expression_references_five_args() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    let r = RustGdextApiMap.map_free_call("bezier_derivative", &args).unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{4}"),
        "bezier_derivative must reference all five args: {:?}", r.expression
    );
}

// ── cubic_interpolate_angle ───────────────────────────────────────────────────

#[test]
fn test_cubic_interpolate_angle_returns_some() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    assert!(RustGdextApiMap.map_free_call("cubic_interpolate_angle", &args).is_some());
}

#[test]
fn test_cubic_interpolate_angle_expression_references_five_args() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    let r = RustGdextApiMap.map_free_call("cubic_interpolate_angle", &args).unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{4}"),
        "cubic_interpolate_angle must reference all five args: {:?}", r.expression
    );
}

// ── cubic_interpolate_in_time ─────────────────────────────────────────────────

#[test]
fn test_cubic_interpolate_in_time_returns_some() {
    let args = [
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
    ];
    assert!(RustGdextApiMap.map_free_call("cubic_interpolate_in_time", &args).is_some());
}

#[test]
fn test_cubic_interpolate_in_time_expression_references_eight_args() {
    let args = [
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
    ];
    let r = RustGdextApiMap.map_free_call("cubic_interpolate_in_time", &args).unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{7}"),
        "cubic_interpolate_in_time must reference all eight args: {:?}", r.expression
    );
}

// ── cubic_interpolate_angle_in_time ──────────────────────────────────────────

#[test]
fn test_cubic_interpolate_angle_in_time_returns_some() {
    let args = [
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
    ];
    assert!(RustGdextApiMap.map_free_call("cubic_interpolate_angle_in_time", &args).is_some());
}

#[test]
fn test_cubic_interpolate_angle_in_time_expression_references_eight_args() {
    let args = [
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
        InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float,
    ];
    let r = RustGdextApiMap.map_free_call("cubic_interpolate_angle_in_time", &args).unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{7}"),
        "cubic_interpolate_angle_in_time must reference all eight args: {:?}", r.expression
    );
}

// ── rotate_toward ─────────────────────────────────────────────────────────────

#[test]
fn test_rotate_toward_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("rotate_toward", &[InferredType::Float, InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_rotate_toward_expression_references_three_args() {
    let r = RustGdextApiMap
        .map_free_call("rotate_toward", &[InferredType::Float, InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{1}") && r.expression.contains("{2}"),
        "rotate_toward must reference all three args: {:?}", r.expression
    );
}

// ── no spurious imports ───────────────────────────────────────────────────────

#[test]
fn test_phase18_math_functions_have_no_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("sinh",        &[InferredType::Float]),
        ("cosh",        &[InferredType::Float]),
        ("tanh",        &[InferredType::Float]),
        ("is_finite",   &[InferredType::Float]),
        ("angle_difference", &[InferredType::Float, InferredType::Float]),
    ];
    for (name, args) in cases {
        let r = RustGdextApiMap
            .map_free_call(name, args)
            .unwrap_or_else(|| panic!("{name} must be mapped"));
        assert!(r.required_imports.is_empty(), "{name} should have no imports");
    }
}
