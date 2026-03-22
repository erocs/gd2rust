use super::*;

fn input() -> InferredType {
    InferredType::Class("Input".into())
}

// ── is_key_pressed ────────────────────────────────────────────────────────────

#[test]
fn test_is_key_pressed_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&input(), "is_key_pressed", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_is_key_pressed_expression_uses_input_singleton() {
    let r = RustGdextApiMap
        .map_method_call(&input(), "is_key_pressed", &[InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in: {:?}", r.expression
    );
}

#[test]
fn test_is_key_pressed_expression_contains_method_name() {
    let r = RustGdextApiMap
        .map_method_call(&input(), "is_key_pressed", &[InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("is_key_pressed"),
        "expected 'is_key_pressed' in: {:?}", r.expression
    );
}

// ── is_mouse_button_pressed ───────────────────────────────────────────────────

#[test]
fn test_is_mouse_button_pressed_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&input(), "is_mouse_button_pressed", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_is_mouse_button_pressed_expression_uses_input_singleton() {
    let r = RustGdextApiMap
        .map_method_call(&input(), "is_mouse_button_pressed", &[InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in: {:?}", r.expression
    );
}

// ── get_mouse_position ────────────────────────────────────────────────────────

#[test]
fn test_get_mouse_position_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&input(), "get_mouse_position", &[])
            .is_some()
    );
}

#[test]
fn test_get_mouse_position_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&input(), "get_mouse_position", &[])
        .unwrap();
    assert!(
        r.expression.contains("get_mouse_position"),
        "expected 'get_mouse_position' in: {:?}", r.expression
    );
}

// ── warp_mouse ────────────────────────────────────────────────────────────────

#[test]
fn test_warp_mouse_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&input(), "warp_mouse", &[InferredType::Vector2])
            .is_some()
    );
}

#[test]
fn test_warp_mouse_expression_contains_warp_mouse() {
    let r = RustGdextApiMap
        .map_method_call(&input(), "warp_mouse", &[InferredType::Vector2])
        .unwrap();
    assert!(
        r.expression.contains("warp_mouse"),
        "expected 'warp_mouse' in: {:?}", r.expression
    );
}

// ── get_last_mouse_velocity ───────────────────────────────────────────────────

#[test]
fn test_get_last_mouse_velocity_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&input(), "get_last_mouse_velocity", &[])
            .is_some()
    );
}

#[test]
fn test_get_last_mouse_velocity_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&input(), "get_last_mouse_velocity", &[])
        .unwrap();
    assert!(
        r.expression.contains("get_last_mouse_velocity"),
        "expected 'get_last_mouse_velocity' in: {:?}", r.expression
    );
}

// ── set_action_deadzone ───────────────────────────────────────────────────────

#[test]
fn test_set_action_deadzone_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(
                &input(),
                "set_action_deadzone",
                &[InferredType::GdString, InferredType::Float]
            )
            .is_some()
    );
}

#[test]
fn test_set_action_deadzone_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(
            &input(),
            "set_action_deadzone",
            &[InferredType::GdString, InferredType::Float],
        )
        .unwrap();
    assert!(
        r.expression.contains("set_action_deadzone"),
        "expected 'set_action_deadzone' in: {:?}", r.expression
    );
}

// ── all extended input methods use Input::singleton() ─────────────────────────

#[test]
fn test_all_extended_input_methods_use_singleton() {
    let cases: &[(&str, &[InferredType])] = &[
        ("is_key_pressed",           &[InferredType::Int]),
        ("is_mouse_button_pressed",  &[InferredType::Int]),
        ("get_mouse_position",       &[]),
        ("get_last_mouse_velocity",  &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&input(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Input"));
        assert!(
            r.expression.contains("Input::singleton()"),
            "{method} must use Input::singleton()"
        );
    }
}
