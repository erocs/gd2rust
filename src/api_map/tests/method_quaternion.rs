use super::*;

fn quat() -> InferredType { InferredType::Quaternion }
fn v3() -> InferredType { InferredType::Vector3 }

// ── slerp ─────────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_slerp_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&quat(), "slerp", &[quat(), InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_quaternion_slerp_expression_contains_slerp() {
    let r = RustGdextApiMap
        .map_method_call(&quat(), "slerp", &[quat(), InferredType::Float])
        .unwrap();
    assert!(r.expression.contains("slerp"), "expected 'slerp' in: {:?}", r.expression);
}

// ── normalized ────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_normalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&quat(), "normalized", &[]).is_some());
}

#[test]
fn test_quaternion_normalized_expression_contains_normalized() {
    let r = RustGdextApiMap.map_method_call(&quat(), "normalized", &[]).unwrap();
    assert!(
        r.expression.contains("normalized"),
        "expected 'normalized' in: {:?}", r.expression
    );
}

// ── inverse ───────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_inverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&quat(), "inverse", &[]).is_some());
}

#[test]
fn test_quaternion_inverse_expression_contains_inverse() {
    let r = RustGdextApiMap.map_method_call(&quat(), "inverse", &[]).unwrap();
    assert!(
        r.expression.contains("inverse"),
        "expected 'inverse' in: {:?}", r.expression
    );
}

// ── length ────────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_length_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&quat(), "length", &[]).is_some());
}

#[test]
fn test_quaternion_length_expression_contains_length() {
    let r = RustGdextApiMap.map_method_call(&quat(), "length", &[]).unwrap();
    assert!(
        r.expression.contains("length"),
        "expected 'length' in: {:?}", r.expression
    );
}

// ── dot ───────────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_dot_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&quat(), "dot", &[quat()]).is_some());
}

#[test]
fn test_quaternion_dot_expression_contains_dot() {
    let r = RustGdextApiMap.map_method_call(&quat(), "dot", &[quat()]).unwrap();
    assert!(r.expression.contains("dot"), "expected 'dot' in: {:?}", r.expression);
}

// ── angle_to ──────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_angle_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&quat(), "angle_to", &[quat()]).is_some());
}

#[test]
fn test_quaternion_angle_to_expression_contains_angle_to() {
    let r = RustGdextApiMap.map_method_call(&quat(), "angle_to", &[quat()]).unwrap();
    assert!(
        r.expression.contains("angle_to"),
        "expected 'angle_to' in: {:?}", r.expression
    );
}

// ── get_euler ─────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_get_euler_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&quat(), "get_euler", &[]).is_some());
}

#[test]
fn test_quaternion_get_euler_expression_contains_euler() {
    let r = RustGdextApiMap.map_method_call(&quat(), "get_euler", &[]).unwrap();
    assert!(
        r.expression.contains("euler"),
        "expected 'euler' in: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_quaternion_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("normalized", &[]),
        ("inverse",    &[]),
        ("length",     &[]),
        ("get_euler",  &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&quat(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Quaternion"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_quaternion_unknown_method_returns_none() {
    assert!(
        RustGdextApiMap.map_method_call(&quat(), "totally_unknown_xyz", &[]).is_none()
    );
}
