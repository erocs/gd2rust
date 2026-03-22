use super::*;

fn t3d() -> InferredType { InferredType::Transform3D }
fn v3() -> InferredType { InferredType::Vector3 }

// Phase 16: Transform3D method mappings.
// Each GDScript method on Transform3D must map to a Rust gdext expression.

// ── affine_inverse ─────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_affine_inverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "affine_inverse", &[]).is_some());
}

#[test]
fn test_transform3d_affine_inverse_expression_contains_affine_inverse() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "affine_inverse", &[]).unwrap();
    assert!(
        r.expression.contains("affine_inverse"),
        "expected 'affine_inverse' in: {:?}", r.expression
    );
}

// ── orthonormalized ────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_orthonormalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "orthonormalized", &[]).is_some());
}

#[test]
fn test_transform3d_orthonormalized_expression_contains_orthonormalized() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "orthonormalized", &[]).unwrap();
    assert!(
        r.expression.contains("orthonormalized"),
        "expected 'orthonormalized' in: {:?}", r.expression
    );
}

// ── rotated ───────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_rotated_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&t3d(), "rotated", &[v3(), InferredType::Float]).is_some()
    );
}

#[test]
fn test_transform3d_rotated_expression_contains_rotated() {
    let r = RustGdextApiMap
        .map_method_call(&t3d(), "rotated", &[v3(), InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("rotated"),
        "expected 'rotated' in: {:?}", r.expression
    );
}

// ── scaled ────────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_scaled_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "scaled", &[v3()]).is_some());
}

#[test]
fn test_transform3d_scaled_expression_contains_scaled() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "scaled", &[v3()]).unwrap();
    assert!(
        r.expression.contains("scaled"),
        "expected 'scaled' in: {:?}", r.expression
    );
}

// ── translated ────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_translated_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "translated", &[v3()]).is_some());
}

#[test]
fn test_transform3d_translated_expression_contains_translated() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "translated", &[v3()]).unwrap();
    assert!(
        r.expression.contains("translated"),
        "expected 'translated' in: {:?}", r.expression
    );
}

// ── xform ─────────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_xform_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "xform", &[v3()]).is_some());
}

#[test]
fn test_transform3d_xform_expression_contains_xform() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "xform", &[v3()]).unwrap();
    assert!(
        r.expression.contains("xform") || r.expression.contains("*"),
        "expected 'xform' or '*' operator in: {:?}", r.expression
    );
}

// ── xform_inv ─────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_xform_inv_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "xform_inv", &[v3()]).is_some());
}

#[test]
fn test_transform3d_xform_inv_expression_contains_xform_inv() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "xform_inv", &[v3()]).unwrap();
    assert!(
        r.expression.contains("xform_inv") || r.expression.contains("inverse"),
        "expected 'xform_inv' or 'inverse' in: {:?}", r.expression
    );
}

// ── looking_at ────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_looking_at_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&t3d(), "looking_at", &[v3(), v3()]).is_some()
    );
}

#[test]
fn test_transform3d_looking_at_expression_contains_looking_at() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "looking_at", &[v3(), v3()]).unwrap();
    assert!(
        r.expression.contains("looking_at"),
        "expected 'looking_at' in: {:?}", r.expression
    );
}

// ── get_origin ────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_get_origin_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "get_origin", &[]).is_some());
}

#[test]
fn test_transform3d_get_origin_expression_contains_origin() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "get_origin", &[]).unwrap();
    assert!(
        r.expression.contains("origin"),
        "expected 'origin' in: {:?}", r.expression
    );
}

// ── get_basis ─────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_get_basis_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "get_basis", &[]).is_some());
}

#[test]
fn test_transform3d_get_basis_expression_contains_basis() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "get_basis", &[]).unwrap();
    assert!(
        r.expression.contains("basis"),
        "expected 'basis' in: {:?}", r.expression
    );
}

// ── interpolate_with ──────────────────────────────────────────────────────────

#[test]
fn test_transform3d_interpolate_with_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&t3d(), "interpolate_with", &[t3d(), InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_transform3d_interpolate_with_expression_contains_interpolate_with() {
    let r = RustGdextApiMap
        .map_method_call(&t3d(), "interpolate_with", &[t3d(), InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("interpolate_with"),
        "expected 'interpolate_with' in: {:?}", r.expression
    );
}

// ── inverse ───────────────────────────────────────────────────────────────────

#[test]
fn test_transform3d_inverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&t3d(), "inverse", &[]).is_some());
}

#[test]
fn test_transform3d_inverse_expression_contains_inverse() {
    let r = RustGdextApiMap.map_method_call(&t3d(), "inverse", &[]).unwrap();
    assert!(
        r.expression.contains("inverse"),
        "expected 'inverse' in: {:?}", r.expression
    );
}

// ── no required imports ───────────────────────────────────────────────────────

#[test]
fn test_transform3d_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("affine_inverse",  &[]),
        ("orthonormalized", &[]),
        ("inverse",         &[]),
        ("get_origin",      &[]),
        ("get_basis",       &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&t3d(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Transform3D"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_transform3d_unknown_method_returns_none() {
    assert!(
        RustGdextApiMap.map_method_call(&t3d(), "totally_unknown_xyz", &[]).is_none()
    );
}
