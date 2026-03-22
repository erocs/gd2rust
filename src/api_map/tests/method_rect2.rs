use super::*;

fn rect2() -> InferredType { InferredType::Rect2 }
fn rect2i() -> InferredType { InferredType::Rect2i }
fn v2() -> InferredType { InferredType::Vector2 }

// ── abs ───────────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "abs", &[]).is_some());
}

#[test]
fn test_rect2_abs_expression_contains_abs() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "abs", &[]).unwrap();
    assert!(r.expression.contains("abs"), "expected 'abs' in: {:?}", r.expression);
}

#[test]
fn test_rect2i_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2i(), "abs", &[]).is_some());
}

// ── get_center ────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_get_center_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "get_center", &[]).is_some());
}

#[test]
fn test_rect2_get_center_expression_contains_get_center() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "get_center", &[]).unwrap();
    assert!(
        r.expression.contains("get_center"),
        "expected 'get_center' in: {:?}", r.expression
    );
}

#[test]
fn test_rect2i_get_center_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2i(), "get_center", &[]).is_some());
}

// ── get_area ──────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_get_area_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "get_area", &[]).is_some());
}

#[test]
fn test_rect2_get_area_expression_contains_get_area() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "get_area", &[]).unwrap();
    assert!(
        r.expression.contains("get_area"),
        "expected 'get_area' in: {:?}", r.expression
    );
}

// ── has_point ─────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_has_point_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "has_point", &[v2()]).is_some());
}

#[test]
fn test_rect2_has_point_expression_contains_has_point() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "has_point", &[v2()]).unwrap();
    assert!(
        r.expression.contains("has_point"),
        "expected 'has_point' in: {:?}", r.expression
    );
}

// ── intersects ────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_intersects_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "intersects", &[rect2()]).is_some());
}

#[test]
fn test_rect2_intersects_expression_contains_intersects() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "intersects", &[rect2()]).unwrap();
    assert!(
        r.expression.contains("intersects"),
        "expected 'intersects' in: {:?}", r.expression
    );
}

// ── merge ─────────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_merge_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "merge", &[rect2()]).is_some());
}

#[test]
fn test_rect2_merge_expression_contains_merge() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "merge", &[rect2()]).unwrap();
    assert!(
        r.expression.contains("merge"),
        "expected 'merge' in: {:?}", r.expression
    );
}

// ── grow ──────────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_grow_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "grow", &[InferredType::Float]).is_some());
}

#[test]
fn test_rect2_grow_expression_contains_grow() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "grow", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains("grow"), "expected 'grow' in: {:?}", r.expression);
}

// ── grow_individual ───────────────────────────────────────────────────────────

#[test]
fn test_rect2_grow_individual_returns_some() {
    let args = [InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float];
    assert!(RustGdextApiMap.map_method_call(&rect2(), "grow_individual", &args).is_some());
}

#[test]
fn test_rect2_grow_individual_expression_contains_grow_individual() {
    let args = [InferredType::Float, InferredType::Float, InferredType::Float, InferredType::Float];
    let r = RustGdextApiMap.map_method_call(&rect2(), "grow_individual", &args).unwrap();
    assert!(
        r.expression.contains("grow_individual"),
        "expected 'grow_individual' in: {:?}", r.expression
    );
}

// ── expand ────────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_expand_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "expand", &[v2()]).is_some());
}

#[test]
fn test_rect2_expand_expression_contains_expand() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "expand", &[v2()]).unwrap();
    assert!(r.expression.contains("expand"), "expected 'expand' in: {:?}", r.expression);
}

// ── encloses ──────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_encloses_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "encloses", &[rect2()]).is_some());
}

#[test]
fn test_rect2_encloses_expression_contains_encloses() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "encloses", &[rect2()]).unwrap();
    assert!(
        r.expression.contains("encloses"),
        "expected 'encloses' in: {:?}", r.expression
    );
}

// ── intersection ──────────────────────────────────────────────────────────────

#[test]
fn test_rect2_intersection_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "intersection", &[rect2()]).is_some());
}

#[test]
fn test_rect2_intersection_expression_contains_intersection() {
    let r = RustGdextApiMap.map_method_call(&rect2(), "intersection", &[rect2()]).unwrap();
    assert!(
        r.expression.contains("intersection"),
        "expected 'intersection' in: {:?}", r.expression
    );
}

// ── no imports ────────────────────────────────────────────────────────────────

#[test]
fn test_rect2_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("abs",        &[]),
        ("get_center", &[]),
        ("get_area",   &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&rect2(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Rect2"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_rect2_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&rect2(), "totally_unknown_xyz", &[]).is_none());
}
