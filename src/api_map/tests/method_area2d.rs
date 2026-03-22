use super::*;

fn area2d() -> InferredType {
    InferredType::Class("Area2D".into())
}

fn area3d() -> InferredType {
    InferredType::Class("Area3D".into())
}

// ── get_overlapping_bodies ───────────────────────────────────────────────────

#[test]
fn test_area2d_get_overlapping_bodies_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&area2d(), "get_overlapping_bodies", &[]).is_some());
}

#[test]
fn test_area2d_get_overlapping_bodies_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&area2d(), "get_overlapping_bodies", &[]).unwrap();
    assert!(
        r.expression.contains("get_overlapping_bodies"),
        "expected 'get_overlapping_bodies' in: {:?}", r.expression
    );
}

#[test]
fn test_area2d_get_overlapping_bodies_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&area2d(), "get_overlapping_bodies", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_overlapping_bodies is non-mutating: {:?}", r.expression
    );
}

// ── get_overlapping_areas ────────────────────────────────────────────────────

#[test]
fn test_area2d_get_overlapping_areas_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&area2d(), "get_overlapping_areas", &[]).is_some());
}

#[test]
fn test_area2d_get_overlapping_areas_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&area2d(), "get_overlapping_areas", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_overlapping_areas is non-mutating: {:?}", r.expression
    );
}

// ── has_overlapping_bodies / has_overlapping_areas ───────────────────────────

#[test]
fn test_area2d_has_overlapping_bodies_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&area2d(), "has_overlapping_bodies", &[]).is_some());
}

#[test]
fn test_area2d_has_overlapping_areas_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&area2d(), "has_overlapping_areas", &[]).is_some());
}

// ── set_monitoring / set_monitorable ─────────────────────────────────────────

#[test]
fn test_area2d_set_monitoring_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&area2d(), "set_monitoring", &[InferredType::Bool]).is_some()
    );
}

#[test]
fn test_area2d_set_monitoring_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&area2d(), "set_monitoring", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_monitoring is mutating: {:?}", r.expression
    );
}

#[test]
fn test_area2d_set_monitorable_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&area2d(), "set_monitorable", &[InferredType::Bool])
            .is_some()
    );
}

// ── Area3D mirrors ───────────────────────────────────────────────────────────

#[test]
fn test_area3d_get_overlapping_bodies_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&area3d(), "get_overlapping_bodies", &[]).is_some());
}

#[test]
fn test_area3d_has_overlapping_bodies_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&area3d(), "has_overlapping_bodies", &[]).is_some());
}

// ── no spurious imports ──────────────────────────────────────────────────────

#[test]
fn test_area2d_overlap_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("get_overlapping_bodies", &[]),
        ("get_overlapping_areas",  &[]),
        ("has_overlapping_bodies", &[]),
        ("has_overlapping_areas",  &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&area2d(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Area2D"));
        assert!(
            r.required_imports.is_empty(),
            "{method} should have no imports"
        );
    }
}
