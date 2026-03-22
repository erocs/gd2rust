use super::*;

fn cb2d() -> InferredType {
    InferredType::Class("CharacterBody2D".into())
}

fn cb3d() -> InferredType {
    InferredType::Class("CharacterBody3D".into())
}

fn v2() -> InferredType { InferredType::Vector2 }

// ── move_and_slide ───────────────────────────────────────────────────────────

#[test]
fn test_cb2d_move_and_slide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "move_and_slide", &[]).is_some());
}

#[test]
fn test_cb2d_move_and_slide_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&cb2d(), "move_and_slide", &[]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "move_and_slide modifies state; expected base_mut: {:?}", r.expression
    );
}

#[test]
fn test_cb2d_move_and_slide_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&cb2d(), "move_and_slide", &[]).unwrap();
    assert!(
        r.expression.contains("move_and_slide"),
        "expected 'move_and_slide' in: {:?}", r.expression
    );
}

// ── move_and_collide ─────────────────────────────────────────────────────────

#[test]
fn test_cb2d_move_and_collide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "move_and_collide", &[v2()]).is_some());
}

#[test]
fn test_cb2d_move_and_collide_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&cb2d(), "move_and_collide", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "move_and_collide is mutating: {:?}", r.expression
    );
}

// ── is_on_floor / is_on_wall / is_on_ceiling ─────────────────────────────────

#[test]
fn test_cb2d_is_on_floor_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "is_on_floor", &[]).is_some());
}

#[test]
fn test_cb2d_is_on_floor_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&cb2d(), "is_on_floor", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "is_on_floor is non-mutating: {:?}", r.expression
    );
}

#[test]
fn test_cb2d_is_on_wall_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "is_on_wall", &[]).is_some());
}

#[test]
fn test_cb2d_is_on_ceiling_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "is_on_ceiling", &[]).is_some());
}

// ── slide collision accessors ────────────────────────────────────────────────

#[test]
fn test_cb2d_get_slide_collision_count_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "get_slide_collision_count", &[]).is_some());
}

#[test]
fn test_cb2d_get_slide_collision_count_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&cb2d(), "get_slide_collision_count", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_slide_collision_count is non-mutating: {:?}", r.expression
    );
}

#[test]
fn test_cb2d_get_last_slide_collision_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "get_last_slide_collision", &[]).is_some());
}

// ── floor/wall normals ───────────────────────────────────────────────────────

#[test]
fn test_cb2d_get_floor_normal_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "get_floor_normal", &[]).is_some());
}

#[test]
fn test_cb2d_get_wall_normal_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "get_wall_normal", &[]).is_some());
}

// ── apply_floor_snap ─────────────────────────────────────────────────────────

#[test]
fn test_cb2d_apply_floor_snap_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb2d(), "apply_floor_snap", &[]).is_some());
}

#[test]
fn test_cb2d_apply_floor_snap_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&cb2d(), "apply_floor_snap", &[]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_floor_snap is mutating: {:?}", r.expression
    );
}

// ── CharacterBody3D mirrors ──────────────────────────────────────────────────

#[test]
fn test_cb3d_move_and_slide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb3d(), "move_and_slide", &[]).is_some());
}

#[test]
fn test_cb3d_is_on_floor_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb3d(), "is_on_floor", &[]).is_some());
}

#[test]
fn test_cb3d_is_on_wall_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&cb3d(), "is_on_wall", &[]).is_some());
}

// ── no spurious imports ──────────────────────────────────────────────────────

#[test]
fn test_character_body_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("move_and_slide", &[]),
        ("is_on_floor",    &[]),
        ("is_on_wall",     &[]),
        ("is_on_ceiling",  &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&cb2d(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for CharacterBody2D"));
        assert!(
            r.required_imports.is_empty(),
            "{method} should have no required imports"
        );
    }
}
