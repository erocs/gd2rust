use super::*;

fn camera2d() -> InferredType { InferredType::Class("Camera2D".into()) }
fn camera3d() -> InferredType { InferredType::Class("Camera3D".into()) }
fn v2() -> InferredType { InferredType::Vector2 }
fn v3() -> InferredType { InferredType::Vector3 }

// ── Camera2D: make_current ────────────────────────────────────────────────────

#[test]
fn test_camera2d_make_current_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&camera2d(), "make_current", &[]).is_some());
}

#[test]
fn test_camera2d_make_current_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&camera2d(), "make_current", &[])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "make_current should use base_mut(): {:?}", r.expression
    );
}

// ── Camera2D: is_current ──────────────────────────────────────────────────────

#[test]
fn test_camera2d_is_current_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&camera2d(), "is_current", &[]).is_some());
}

#[test]
fn test_camera2d_is_current_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&camera2d(), "is_current", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "is_current should use self.base(): {:?}", r.expression
    );
}

// ── Camera2D: reset_smoothing ─────────────────────────────────────────────────

#[test]
fn test_camera2d_reset_smoothing_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&camera2d(), "reset_smoothing", &[]).is_some()
    );
}

#[test]
fn test_camera2d_reset_smoothing_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&camera2d(), "reset_smoothing", &[])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "reset_smoothing should use base_mut(): {:?}", r.expression
    );
}

// ── Camera2D: set_zoom ────────────────────────────────────────────────────────

#[test]
fn test_camera2d_set_zoom_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&camera2d(), "set_zoom", &[v2()]).is_some());
}

#[test]
fn test_camera2d_set_zoom_uses_base_mut() {
    let r = RustGdextApiMap.map_method_call(&camera2d(), "set_zoom", &[v2()]).unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "set_zoom should use base_mut(): {:?}", r.expression
    );
}

// ── Camera2D: get_zoom ────────────────────────────────────────────────────────

#[test]
fn test_camera2d_get_zoom_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&camera2d(), "get_zoom", &[]).is_some());
}

#[test]
fn test_camera2d_get_zoom_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&camera2d(), "get_zoom", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "get_zoom should use self.base(): {:?}", r.expression
    );
}

// ── Camera3D: make_current ────────────────────────────────────────────────────

#[test]
fn test_camera3d_make_current_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&camera3d(), "make_current", &[]).is_some());
}

#[test]
fn test_camera3d_make_current_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&camera3d(), "make_current", &[])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "Camera3D.make_current should use base_mut(): {:?}", r.expression
    );
}

// ── Camera3D: is_current ──────────────────────────────────────────────────────

#[test]
fn test_camera3d_is_current_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&camera3d(), "is_current", &[]).is_some());
}

// ── Camera3D: get_camera_transform ────────────────────────────────────────────

#[test]
fn test_camera3d_get_camera_transform_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&camera3d(), "get_camera_transform", &[])
            .is_some()
    );
}

#[test]
fn test_camera3d_get_camera_transform_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&camera3d(), "get_camera_transform", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "get_camera_transform should use self.base(): {:?}", r.expression
    );
}

// ── Camera3D: project_ray_origin ──────────────────────────────────────────────

#[test]
fn test_camera3d_project_ray_origin_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&camera3d(), "project_ray_origin", &[v2()])
            .is_some()
    );
}

#[test]
fn test_camera3d_project_ray_origin_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&camera3d(), "project_ray_origin", &[v2()])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "project_ray_origin should use self.base(): {:?}", r.expression
    );
}

// ── Camera3D: project_ray_normal ──────────────────────────────────────────────

#[test]
fn test_camera3d_project_ray_normal_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&camera3d(), "project_ray_normal", &[v2()])
            .is_some()
    );
}

// ── no required imports ───────────────────────────────────────────────────────

#[test]
fn test_camera_methods_have_no_required_imports() {
    let cases: &[(&InferredType, &str, &[InferredType])] = &[
        (&camera2d(), "make_current", &[]),
        (&camera2d(), "is_current",   &[]),
        (&camera3d(), "make_current", &[]),
        (&camera3d(), "is_current",   &[]),
    ];
    for (ty, method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(ty, method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for camera type"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}
