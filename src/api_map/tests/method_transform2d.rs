use super::*;

fn t2d() -> InferredType { InferredType::Transform2D }
fn v2() -> InferredType { InferredType::Vector2 }

// ── affine_inverse ────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_affine_inverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "affine_inverse", &[]).is_some());
}

#[test]
fn test_transform2d_affine_inverse_expression_contains_affine_inverse() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "affine_inverse", &[]).unwrap();
    assert!(
        r.expression.contains("affine_inverse"),
        "expected 'affine_inverse' in: {:?}", r.expression
    );
}

// ── orthonormalized ───────────────────────────────────────────────────────────

#[test]
fn test_transform2d_orthonormalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "orthonormalized", &[]).is_some());
}

#[test]
fn test_transform2d_orthonormalized_expression_contains_orthonormalized() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "orthonormalized", &[]).unwrap();
    assert!(
        r.expression.contains("orthonormalized"),
        "expected 'orthonormalized' in: {:?}", r.expression
    );
}

// ── rotated ───────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_rotated_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&t2d(), "rotated", &[InferredType::Float]).is_some()
    );
}

#[test]
fn test_transform2d_rotated_expression_contains_rotated() {
    let r = RustGdextApiMap
        .map_method_call(&t2d(), "rotated", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("rotated"),
        "expected 'rotated' in: {:?}", r.expression
    );
}

// ── scaled ────────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_scaled_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "scaled", &[v2()]).is_some());
}

#[test]
fn test_transform2d_scaled_expression_contains_scaled() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "scaled", &[v2()]).unwrap();
    assert!(
        r.expression.contains("scaled"),
        "expected 'scaled' in: {:?}", r.expression
    );
}

// ── translated ────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_translated_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "translated", &[v2()]).is_some());
}

#[test]
fn test_transform2d_translated_expression_contains_translated() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "translated", &[v2()]).unwrap();
    assert!(
        r.expression.contains("translated"),
        "expected 'translated' in: {:?}", r.expression
    );
}

// ── xform ─────────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_xform_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "xform", &[v2()]).is_some());
}

#[test]
fn test_transform2d_xform_expression_contains_xform() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "xform", &[v2()]).unwrap();
    assert!(
        r.expression.contains("xform") || r.expression.contains("*"),
        "expected 'xform' or '*' in: {:?}", r.expression
    );
}

// ── xform_inv ─────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_xform_inv_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "xform_inv", &[v2()]).is_some());
}

#[test]
fn test_transform2d_xform_inv_expression_contains_xform_inv() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "xform_inv", &[v2()]).unwrap();
    assert!(
        r.expression.contains("xform_inv") || r.expression.contains("inverse"),
        "expected 'xform_inv' or 'inverse' in: {:?}", r.expression
    );
}

// ── looking_at ────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_looking_at_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "looking_at", &[v2()]).is_some());
}

#[test]
fn test_transform2d_looking_at_expression_contains_looking_at() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "looking_at", &[v2()]).unwrap();
    assert!(
        r.expression.contains("looking_at"),
        "expected 'looking_at' in: {:?}", r.expression
    );
}

// ── get_rotation ──────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_get_rotation_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "get_rotation", &[]).is_some());
}

#[test]
fn test_transform2d_get_rotation_expression_contains_get_rotation() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "get_rotation", &[]).unwrap();
    assert!(
        r.expression.contains("get_rotation") || r.expression.contains("rotation"),
        "expected rotation accessor in: {:?}", r.expression
    );
}

// ── get_scale ─────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_get_scale_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "get_scale", &[]).is_some());
}

#[test]
fn test_transform2d_get_scale_expression_contains_scale() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "get_scale", &[]).unwrap();
    assert!(
        r.expression.contains("scale"),
        "expected 'scale' in: {:?}", r.expression
    );
}

// ── get_origin ────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_get_origin_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t2d(), "get_origin", &[]).is_some());
}

#[test]
fn test_transform2d_get_origin_expression_contains_origin() {
    let r = RustGdextApiMap.map_method_call(&t2d(), "get_origin", &[]).unwrap();
    assert!(
        r.expression.contains("origin"),
        "expected 'origin' in: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_transform2d_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("affine_inverse",  &[]),
        ("orthonormalized", &[]),
        ("get_rotation",    &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&t2d(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Transform2D"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_transform2d_unknown_method_returns_none() {
    assert!(
        RustGdextApiMap.map_method_call(&t2d(), "totally_unknown_xyz", &[]).is_none()
    );
}
