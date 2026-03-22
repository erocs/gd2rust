use super::*;

fn control() -> InferredType {
    InferredType::Class("Control".into())
}

fn button() -> InferredType {
    InferredType::Class("Button".into())
}

fn line_edit() -> InferredType {
    InferredType::Class("LineEdit".into())
}

// ── set_size ──────────────────────────────────────────────────────────────────

#[test]
fn test_control_set_size_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&control(), "set_size", &[InferredType::Vector2])
            .is_some()
    );
}

#[test]
fn test_control_set_size_expression_contains_set_size() {
    let r = RustGdextApiMap
        .map_method_call(&control(), "set_size", &[InferredType::Vector2])
        .unwrap();
    assert!(
        r.expression.contains("set_size"),
        "expected 'set_size' in: {:?}", r.expression
    );
}

#[test]
fn test_control_set_size_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&control(), "set_size", &[InferredType::Vector2])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_size must use self.base_mut(): {:?}", r.expression
    );
}

// ── get_size ──────────────────────────────────────────────────────────────────

#[test]
fn test_control_get_size_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&control(), "get_size", &[]).is_some());
}

#[test]
fn test_control_get_size_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&control(), "get_size", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_size must use self.base(): {:?}", r.expression
    );
}

// ── set_custom_minimum_size ───────────────────────────────────────────────────

#[test]
fn test_control_set_custom_minimum_size_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&control(), "set_custom_minimum_size", &[InferredType::Vector2])
            .is_some()
    );
}

#[test]
fn test_control_set_custom_minimum_size_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&control(), "set_custom_minimum_size", &[InferredType::Vector2])
        .unwrap();
    assert!(
        r.expression.contains("set_custom_minimum_size"),
        "expected 'set_custom_minimum_size' in: {:?}", r.expression
    );
}

// ── grab_focus ────────────────────────────────────────────────────────────────

#[test]
fn test_control_grab_focus_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&control(), "grab_focus", &[]).is_some());
}

#[test]
fn test_control_grab_focus_expression_contains_grab_focus() {
    let r = RustGdextApiMap.map_method_call(&control(), "grab_focus", &[]).unwrap();
    assert!(
        r.expression.contains("grab_focus"),
        "expected 'grab_focus' in: {:?}", r.expression
    );
}

#[test]
fn test_control_grab_focus_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&control(), "grab_focus", &[]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "grab_focus must use self.base_mut(): {:?}", r.expression
    );
}

// ── release_focus ─────────────────────────────────────────────────────────────

#[test]
fn test_control_release_focus_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&control(), "release_focus", &[]).is_some());
}

#[test]
fn test_control_release_focus_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&control(), "release_focus", &[]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "release_focus must use self.base_mut(): {:?}", r.expression
    );
}

// ── has_focus ─────────────────────────────────────────────────────────────────

#[test]
fn test_control_has_focus_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&control(), "has_focus", &[]).is_some());
}

#[test]
fn test_control_has_focus_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&control(), "has_focus", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "has_focus must use self.base(): {:?}", r.expression
    );
}

// ── Button and LineEdit also route through Control surface ────────────────────

#[test]
fn test_button_grab_focus_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&button(), "grab_focus", &[]).is_some());
}

#[test]
fn test_line_edit_grab_focus_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&line_edit(), "grab_focus", &[]).is_some());
}

#[test]
fn test_button_get_size_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&button(), "get_size", &[]).is_some());
}
