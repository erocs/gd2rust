use super::*;

fn plane() -> InferredType { InferredType::Plane }
fn v3() -> InferredType { InferredType::Vector3 }

// ── intersect_3 ───────────────────────────────────────────────────────────────

#[test]
fn test_plane_intersect_3_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&plane(), "intersect_3", &[plane(), plane()])
            .is_some()
    );
}

#[test]
fn test_plane_intersect_3_expression_contains_intersect_3() {
    let r = RustGdextApiMap
        .map_method_call(&plane(), "intersect_3", &[plane(), plane()])
        .unwrap();
    assert!(
        r.expression.contains("intersect_3"),
        "expected 'intersect_3' in: {:?}", r.expression
    );
}

// ── intersects_ray ────────────────────────────────────────────────────────────

#[test]
fn test_plane_intersects_ray_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&plane(), "intersects_ray", &[v3(), v3()])
            .is_some()
    );
}

#[test]
fn test_plane_intersects_ray_expression_contains_intersects_ray() {
    let r = RustGdextApiMap
        .map_method_call(&plane(), "intersects_ray", &[v3(), v3()])
        .unwrap();
    assert!(
        r.expression.contains("intersects_ray"),
        "expected 'intersects_ray' in: {:?}", r.expression
    );
}

// ── intersects_segment ────────────────────────────────────────────────────────

#[test]
fn test_plane_intersects_segment_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&plane(), "intersects_segment", &[v3(), v3()])
            .is_some()
    );
}

#[test]
fn test_plane_intersects_segment_expression_contains_intersects_segment() {
    let r = RustGdextApiMap
        .map_method_call(&plane(), "intersects_segment", &[v3(), v3()])
        .unwrap();
    assert!(
        r.expression.contains("intersects_segment"),
        "expected 'intersects_segment' in: {:?}", r.expression
    );
}

// ── is_point_over ─────────────────────────────────────────────────────────────

#[test]
fn test_plane_is_point_over_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&plane(), "is_point_over", &[v3()]).is_some());
}

#[test]
fn test_plane_is_point_over_expression_contains_is_point_over() {
    let r = RustGdextApiMap
        .map_method_call(&plane(), "is_point_over", &[v3()])
        .unwrap();
    assert!(
        r.expression.contains("is_point_over"),
        "expected 'is_point_over' in: {:?}", r.expression
    );
}

// ── normalized ────────────────────────────────────────────────────────────────

#[test]
fn test_plane_normalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&plane(), "normalized", &[]).is_some());
}

#[test]
fn test_plane_normalized_expression_contains_normalized() {
    let r = RustGdextApiMap.map_method_call(&plane(), "normalized", &[]).unwrap();
    assert!(
        r.expression.contains("normalized"),
        "expected 'normalized' in: {:?}", r.expression
    );
}

// ── project ───────────────────────────────────────────────────────────────────

#[test]
fn test_plane_project_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&plane(), "project", &[v3()]).is_some());
}

#[test]
fn test_plane_project_expression_contains_project() {
    let r = RustGdextApiMap.map_method_call(&plane(), "project", &[v3()]).unwrap();
    assert!(
        r.expression.contains("project"),
        "expected 'project' in: {:?}", r.expression
    );
}

// ── distance_to ───────────────────────────────────────────────────────────────

#[test]
fn test_plane_distance_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&plane(), "distance_to", &[v3()]).is_some());
}

#[test]
fn test_plane_distance_to_expression_contains_distance_to() {
    let r = RustGdextApiMap.map_method_call(&plane(), "distance_to", &[v3()]).unwrap();
    assert!(
        r.expression.contains("distance_to"),
        "expected 'distance_to' in: {:?}", r.expression
    );
}

// ── has_point ─────────────────────────────────────────────────────────────────

#[test]
fn test_plane_has_point_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&plane(), "has_point", &[v3(), InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_plane_has_point_expression_contains_has_point() {
    let r = RustGdextApiMap
        .map_method_call(&plane(), "has_point", &[v3(), InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("has_point"),
        "expected 'has_point' in: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_plane_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("normalized",    &[]),
        ("is_point_over", &[InferredType::Vector3]),
        ("project",       &[InferredType::Vector3]),
        ("distance_to",   &[InferredType::Vector3]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&plane(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Plane"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_plane_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&plane(), "totally_unknown_xyz", &[]).is_none());
}
