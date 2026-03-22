use super::*;

fn rb2d() -> InferredType {
    InferredType::Class("RigidBody2D".into())
}

fn rb3d() -> InferredType {
    InferredType::Class("RigidBody3D".into())
}

fn v2() -> InferredType { InferredType::Vector2 }
fn v3() -> InferredType { InferredType::Vector3 }
fn float_ty() -> InferredType { InferredType::Float }

// ── get_linear_velocity ───────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_get_linear_velocity_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rb2d(), "get_linear_velocity", &[]).is_some());
}

#[test]
fn test_rigid_body2d_get_linear_velocity_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&rb2d(), "get_linear_velocity", &[]).unwrap();
    assert!(
        r.expression.contains("get_linear_velocity"),
        "expected 'get_linear_velocity' in: {:?}", r.expression
    );
}

#[test]
fn test_rigid_body2d_get_linear_velocity_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&rb2d(), "get_linear_velocity", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_linear_velocity is non-mutating: {:?}", r.expression
    );
}

// ── set_linear_velocity ───────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_set_linear_velocity_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rb2d(), "set_linear_velocity", &[v2()]).is_some());
}

#[test]
fn test_rigid_body2d_set_linear_velocity_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&rb2d(), "set_linear_velocity", &[v2()]).unwrap();
    assert!(
        r.expression.contains("set_linear_velocity"),
        "expected 'set_linear_velocity' in: {:?}", r.expression
    );
}

#[test]
fn test_rigid_body2d_set_linear_velocity_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&rb2d(), "set_linear_velocity", &[v2()]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_linear_velocity must use self.base_mut(): {:?}", r.expression
    );
}

// ── get_angular_velocity ──────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_get_angular_velocity_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rb2d(), "get_angular_velocity", &[]).is_some());
}

#[test]
fn test_rigid_body2d_get_angular_velocity_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&rb2d(), "get_angular_velocity", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_angular_velocity is non-mutating: {:?}", r.expression
    );
}

// ── set_angular_velocity ──────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_set_angular_velocity_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb2d(), "set_angular_velocity", &[float_ty()]).is_some()
    );
}

#[test]
fn test_rigid_body2d_set_angular_velocity_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "set_angular_velocity", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_angular_velocity must use self.base_mut(): {:?}", r.expression
    );
}

// ── get_gravity_scale ─────────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_get_gravity_scale_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rb2d(), "get_gravity_scale", &[]).is_some());
}

#[test]
fn test_rigid_body2d_get_gravity_scale_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&rb2d(), "get_gravity_scale", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_gravity_scale is non-mutating: {:?}", r.expression
    );
}

// ── set_gravity_scale ─────────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_set_gravity_scale_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb2d(), "set_gravity_scale", &[float_ty()]).is_some()
    );
}

#[test]
fn test_rigid_body2d_set_gravity_scale_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "set_gravity_scale", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_gravity_scale must use self.base_mut(): {:?}", r.expression
    );
}

// ── apply_central_impulse ─────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_apply_central_impulse_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb2d(), "apply_central_impulse", &[v2()]).is_some()
    );
}

#[test]
fn test_rigid_body2d_apply_central_impulse_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_central_impulse", &[v2()])
        .unwrap();
    assert!(
        r.expression.contains("apply_central_impulse"),
        "expected 'apply_central_impulse' in: {:?}", r.expression
    );
}

#[test]
fn test_rigid_body2d_apply_central_impulse_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_central_impulse", &[v2()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_central_impulse must use self.base_mut(): {:?}", r.expression
    );
}

// ── apply_impulse ─────────────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_apply_impulse_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&rb2d(), "apply_impulse", &[v2(), v2()])
            .is_some()
    );
}

#[test]
fn test_rigid_body2d_apply_impulse_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_impulse", &[v2(), v2()])
        .unwrap();
    assert!(
        r.expression.contains("apply_impulse"),
        "expected 'apply_impulse' in: {:?}", r.expression
    );
}

#[test]
fn test_rigid_body2d_apply_impulse_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_impulse", &[v2(), v2()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_impulse must use self.base_mut(): {:?}", r.expression
    );
}

// ── apply_central_force ───────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_apply_central_force_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb2d(), "apply_central_force", &[v2()]).is_some()
    );
}

#[test]
fn test_rigid_body2d_apply_central_force_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_central_force", &[v2()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_central_force must use self.base_mut(): {:?}", r.expression
    );
}

// ── apply_force ───────────────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_apply_force_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&rb2d(), "apply_force", &[v2(), v2()])
            .is_some()
    );
}

#[test]
fn test_rigid_body2d_apply_force_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_force", &[v2(), v2()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_force must use self.base_mut(): {:?}", r.expression
    );
}

// ── apply_torque ──────────────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_apply_torque_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb2d(), "apply_torque", &[float_ty()]).is_some()
    );
}

#[test]
fn test_rigid_body2d_apply_torque_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_torque", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("apply_torque"),
        "expected 'apply_torque' in: {:?}", r.expression
    );
}

#[test]
fn test_rigid_body2d_apply_torque_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_torque", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_torque must use self.base_mut(): {:?}", r.expression
    );
}

// ── apply_torque_impulse ──────────────────────────────────────────────────────

#[test]
fn test_rigid_body2d_apply_torque_impulse_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&rb2d(), "apply_torque_impulse", &[float_ty()])
            .is_some()
    );
}

#[test]
fn test_rigid_body2d_apply_torque_impulse_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&rb2d(), "apply_torque_impulse", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "apply_torque_impulse must use self.base_mut(): {:?}", r.expression
    );
}

// ── RigidBody3D mirrors ───────────────────────────────────────────────────────

#[test]
fn test_rigid_body3d_apply_central_impulse_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb3d(), "apply_central_impulse", &[v3()]).is_some()
    );
}

#[test]
fn test_rigid_body3d_get_linear_velocity_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rb3d(), "get_linear_velocity", &[]).is_some());
}

#[test]
fn test_rigid_body3d_set_linear_velocity_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb3d(), "set_linear_velocity", &[v3()]).is_some()
    );
}

#[test]
fn test_rigid_body3d_apply_torque_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&rb3d(), "apply_torque", &[v3()]).is_some()
    );
}

// ── no spurious imports ───────────────────────────────────────────────────────

#[test]
fn test_rigid_body_physics_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("get_linear_velocity",   &[]),
        ("get_angular_velocity",  &[]),
        ("get_gravity_scale",     &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&rb2d(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for RigidBody2D"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}
