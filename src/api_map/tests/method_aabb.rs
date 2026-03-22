use super::*;

fn aabb() -> InferredType { InferredType::Aabb }
fn v3() -> InferredType { InferredType::Vector3 }

// ── abs ───────────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "abs", &[]).is_some());
}

#[test]
fn test_aabb_abs_expression_contains_abs() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "abs", &[]).unwrap();
    assert!(r.expression.contains("abs"), "expected 'abs' in: {:?}", r.expression);
}

// ── encloses ──────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_encloses_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "encloses", &[aabb()]).is_some());
}

#[test]
fn test_aabb_encloses_expression_contains_encloses() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "encloses", &[aabb()]).unwrap();
    assert!(
        r.expression.contains("encloses"),
        "expected 'encloses' in: {:?}", r.expression
    );
}

// ── expand ────────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_expand_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "expand", &[v3()]).is_some());
}

#[test]
fn test_aabb_expand_expression_contains_expand() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "expand", &[v3()]).unwrap();
    assert!(r.expression.contains("expand"), "expected 'expand' in: {:?}", r.expression);
}

// ── get_center ────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_get_center_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "get_center", &[]).is_some());
}

#[test]
fn test_aabb_get_center_expression_contains_get_center() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "get_center", &[]).unwrap();
    assert!(
        r.expression.contains("get_center"),
        "expected 'get_center' in: {:?}", r.expression
    );
}

// ── get_volume ────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_get_volume_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "get_volume", &[]).is_some());
}

#[test]
fn test_aabb_get_volume_expression_contains_get_volume() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "get_volume", &[]).unwrap();
    assert!(
        r.expression.contains("get_volume") || r.expression.contains("volume"),
        "expected 'volume' in: {:?}", r.expression
    );
}

// ── grow ──────────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_grow_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&aabb(), "grow", &[InferredType::Float]).is_some()
    );
}

#[test]
fn test_aabb_grow_expression_contains_grow() {
    let r = RustGdextApiMap
        .map_method_call(&aabb(), "grow", &[InferredType::Float])
        .unwrap();
    assert!(r.expression.contains("grow"), "expected 'grow' in: {:?}", r.expression);
}

// ── has_point ─────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_has_point_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "has_point", &[v3()]).is_some());
}

#[test]
fn test_aabb_has_point_expression_contains_has_point() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "has_point", &[v3()]).unwrap();
    assert!(
        r.expression.contains("has_point"),
        "expected 'has_point' in: {:?}", r.expression
    );
}

// ── intersection ──────────────────────────────────────────────────────────────

#[test]
fn test_aabb_intersection_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "intersection", &[aabb()]).is_some());
}

#[test]
fn test_aabb_intersection_expression_contains_intersection() {
    let r = RustGdextApiMap
        .map_method_call(&aabb(), "intersection", &[aabb()])
        .unwrap();
    assert!(
        r.expression.contains("intersection"),
        "expected 'intersection' in: {:?}", r.expression
    );
}

// ── intersects ────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_intersects_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "intersects", &[aabb()]).is_some());
}

#[test]
fn test_aabb_intersects_expression_contains_intersects() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "intersects", &[aabb()]).unwrap();
    assert!(
        r.expression.contains("intersects"),
        "expected 'intersects' in: {:?}", r.expression
    );
}

// ── merge ─────────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_merge_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "merge", &[aabb()]).is_some());
}

#[test]
fn test_aabb_merge_expression_contains_merge() {
    let r = RustGdextApiMap.map_method_call(&aabb(), "merge", &[aabb()]).unwrap();
    assert!(r.expression.contains("merge"), "expected 'merge' in: {:?}", r.expression);
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_aabb_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("abs",        &[]),
        ("get_center", &[]),
        ("get_volume", &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&aabb(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Aabb"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_aabb_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&aabb(), "totally_unknown_xyz", &[]).is_none());
}
