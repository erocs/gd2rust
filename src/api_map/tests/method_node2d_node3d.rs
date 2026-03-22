use super::*;

fn node2d() -> InferredType {
    InferredType::Class("Node2D".into())
}

fn node3d() -> InferredType {
    InferredType::Class("Node3D".into())
}

fn v2() -> InferredType { InferredType::Vector2 }
fn float_ty() -> InferredType { InferredType::Float }

// ── get_position ─────────────────────────────────────────────────────────────

#[test]
fn test_node2d_get_position_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "get_position", &[]).is_some());
}

#[test]
fn test_node2d_get_position_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "get_position", &[]).unwrap();
    assert!(
        r.expression.contains("get_position"),
        "expected 'get_position' in: {:?}", r.expression
    );
}

#[test]
fn test_node2d_get_position_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "get_position", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_position is non-mutating; expected 'self.base()' without 'self.base_mut()' in: {:?}",
        r.expression
    );
}

// ── set_position ─────────────────────────────────────────────────────────────

#[test]
fn test_node2d_set_position_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "set_position", &[v2()]).is_some());
}

#[test]
fn test_node2d_set_position_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "set_position", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_position is mutating; expected 'self.base_mut()' in: {:?}", r.expression
    );
}

#[test]
fn test_node2d_set_position_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "set_position", &[v2()]).unwrap();
    assert!(
        r.expression.contains("set_position"),
        "expected 'set_position' in: {:?}", r.expression
    );
}

// ── get_rotation / set_rotation ──────────────────────────────────────────────

#[test]
fn test_node2d_get_rotation_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "get_rotation", &[]).is_some());
}

#[test]
fn test_node2d_get_rotation_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "get_rotation", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "expected immutable base for get_rotation: {:?}", r.expression
    );
}

#[test]
fn test_node2d_set_rotation_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "set_rotation", &[float_ty()]).is_some());
}

#[test]
fn test_node2d_set_rotation_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "set_rotation", &[float_ty()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "expected mutable base for set_rotation: {:?}", r.expression
    );
}

// ── get_scale / set_scale ─────────────────────────────────────────────────────

#[test]
fn test_node2d_get_scale_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "get_scale", &[]).is_some());
}

#[test]
fn test_node2d_set_scale_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "set_scale", &[v2()]).is_some());
}

#[test]
fn test_node2d_set_scale_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "set_scale", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "expected mutable base for set_scale: {:?}", r.expression
    );
}

// ── get_global_position / set_global_position ─────────────────────────────────

#[test]
fn test_node2d_get_global_position_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "get_global_position", &[]).is_some());
}

#[test]
fn test_node2d_set_global_position_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "set_global_position", &[v2()]).is_some());
}

#[test]
fn test_node2d_set_global_position_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "set_global_position", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "expected mutable base for set_global_position: {:?}", r.expression
    );
}

// ── translate ────────────────────────────────────────────────────────────────

#[test]
fn test_node2d_translate_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "translate", &[v2()]).is_some());
}

#[test]
fn test_node2d_translate_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "translate", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "translate is mutating: {:?}", r.expression
    );
}

// ── rotate ───────────────────────────────────────────────────────────────────

#[test]
fn test_node2d_rotate_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "rotate", &[float_ty()]).is_some());
}

#[test]
fn test_node2d_rotate_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "rotate", &[float_ty()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "rotate is mutating: {:?}", r.expression
    );
}

// ── look_at ──────────────────────────────────────────────────────────────────

#[test]
fn test_node2d_look_at_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "look_at", &[v2()]).is_some());
}

#[test]
fn test_node2d_look_at_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "look_at", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "look_at is mutating: {:?}", r.expression
    );
}

// ── to_local / to_global ─────────────────────────────────────────────────────

#[test]
fn test_node2d_to_local_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "to_local", &[v2()]).is_some());
}

#[test]
fn test_node2d_to_local_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "to_local", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "to_local is non-mutating: {:?}", r.expression
    );
}

#[test]
fn test_node2d_to_global_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node2d(), "to_global", &[v2()]).is_some());
}

#[test]
fn test_node2d_to_global_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&node2d(), "to_global", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "to_global is non-mutating: {:?}", r.expression
    );
}

// ── Node3D mirrors ───────────────────────────────────────────────────────────

#[test]
fn test_node3d_get_position_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&node3d(), "get_position", &[]).is_some());
}

#[test]
fn test_node3d_set_position_uses_mutable_base() {
    let v3 = InferredType::Vector3;
    let r = RustGdextApiMap.map_method_call(&node3d(), "set_position", &[v3]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "Node3D::set_position must use base_mut: {:?}", r.expression
    );
}

#[test]
fn test_node3d_look_at_returns_some() {
    let v3 = InferredType::Vector3;
    assert!(RustGdextApiMap.map_method_call(&node3d(), "look_at", &[v3]).is_some());
}

// ── no spurious imports ──────────────────────────────────────────────────────

#[test]
fn test_spatial_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("get_position", &[]),
        ("get_rotation", &[]),
        ("get_scale",    &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&node2d(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped"));
        assert!(
            r.required_imports.is_empty(),
            "{method} should have no required imports, got: {:?}", r.required_imports
        );
    }
}
