use super::*;

fn basis() -> InferredType { InferredType::Basis }
fn v3() -> InferredType { InferredType::Vector3 }

// ── orthonormalized ───────────────────────────────────────────────────────────

#[test]
fn test_basis_orthonormalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "orthonormalized", &[]).is_some());
}

#[test]
fn test_basis_orthonormalized_expression_contains_orthonormalized() {
    let r = RustGdextApiMap.map_method_call(&basis(), "orthonormalized", &[]).unwrap();
    assert!(
        r.expression.contains("orthonormalized"),
        "expected 'orthonormalized' in: {:?}", r.expression
    );
}

// ── rotated ───────────────────────────────────────────────────────────────────

#[test]
fn test_basis_rotated_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&basis(), "rotated", &[v3(), InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_basis_rotated_expression_contains_rotated() {
    let r = RustGdextApiMap
        .map_method_call(&basis(), "rotated", &[v3(), InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("rotated"),
        "expected 'rotated' in: {:?}", r.expression
    );
}

// ── scaled ────────────────────────────────────────────────────────────────────

#[test]
fn test_basis_scaled_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "scaled", &[v3()]).is_some());
}

#[test]
fn test_basis_scaled_expression_contains_scaled() {
    let r = RustGdextApiMap.map_method_call(&basis(), "scaled", &[v3()]).unwrap();
    assert!(
        r.expression.contains("scaled"),
        "expected 'scaled' in: {:?}", r.expression
    );
}

// ── slerp ─────────────────────────────────────────────────────────────────────

#[test]
fn test_basis_slerp_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&basis(), "slerp", &[basis(), InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_basis_slerp_expression_contains_slerp() {
    let r = RustGdextApiMap
        .map_method_call(&basis(), "slerp", &[basis(), InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("slerp"),
        "expected 'slerp' in: {:?}", r.expression
    );
}

// ── transposed ────────────────────────────────────────────────────────────────

#[test]
fn test_basis_transposed_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "transposed", &[]).is_some());
}

#[test]
fn test_basis_transposed_expression_contains_transposed() {
    let r = RustGdextApiMap.map_method_call(&basis(), "transposed", &[]).unwrap();
    assert!(
        r.expression.contains("transposed"),
        "expected 'transposed' in: {:?}", r.expression
    );
}

// ── get_euler ─────────────────────────────────────────────────────────────────

#[test]
fn test_basis_get_euler_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "get_euler", &[]).is_some());
}

#[test]
fn test_basis_get_euler_expression_contains_euler() {
    let r = RustGdextApiMap.map_method_call(&basis(), "get_euler", &[]).unwrap();
    assert!(
        r.expression.contains("euler"),
        "expected 'euler' in: {:?}", r.expression
    );
}

// ── inverse ───────────────────────────────────────────────────────────────────

#[test]
fn test_basis_inverse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "inverse", &[]).is_some());
}

#[test]
fn test_basis_inverse_expression_contains_inverse() {
    let r = RustGdextApiMap.map_method_call(&basis(), "inverse", &[]).unwrap();
    assert!(
        r.expression.contains("inverse"),
        "expected 'inverse' in: {:?}", r.expression
    );
}

// ── looking_at ────────────────────────────────────────────────────────────────

#[test]
fn test_basis_looking_at_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "looking_at", &[v3(), v3()]).is_some());
}

#[test]
fn test_basis_looking_at_expression_contains_looking_at() {
    let r = RustGdextApiMap
        .map_method_call(&basis(), "looking_at", &[v3(), v3()])
        .unwrap();
    assert!(
        r.expression.contains("looking_at"),
        "expected 'looking_at' in: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_basis_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("orthonormalized", &[]),
        ("transposed",      &[]),
        ("inverse",         &[]),
        ("get_euler",       &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&basis(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Basis"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_basis_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&basis(), "totally_unknown_xyz", &[]).is_none());
}
