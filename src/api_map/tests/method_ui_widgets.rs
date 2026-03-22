use super::*;

fn button() -> InferredType { InferredType::Class("Button".into()) }
fn lineedit() -> InferredType { InferredType::Class("LineEdit".into()) }
fn textedit() -> InferredType { InferredType::Class("TextEdit".into()) }
fn checkbox() -> InferredType { InferredType::Class("CheckBox".into()) }
fn progressbar() -> InferredType { InferredType::Class("ProgressBar".into()) }
fn hslider() -> InferredType { InferredType::Class("HSlider".into()) }

// ── Button: set_disabled ──────────────────────────────────────────────────────

#[test]
fn test_button_set_disabled_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&button(), "set_disabled", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_button_set_disabled_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&button(), "set_disabled", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "set_disabled should use base_mut(): {:?}", r.expression
    );
}

// ── Button: is_disabled ───────────────────────────────────────────────────────

#[test]
fn test_button_is_disabled_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&button(), "is_disabled", &[]).is_some());
}

#[test]
fn test_button_is_disabled_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&button(), "is_disabled", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "is_disabled should use self.base(): {:?}", r.expression
    );
}

// ── Button: set_pressed ───────────────────────────────────────────────────────

#[test]
fn test_button_set_pressed_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&button(), "set_pressed", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_button_set_pressed_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&button(), "set_pressed", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "set_pressed should use base_mut(): {:?}", r.expression
    );
}

// ── Button: is_pressed ────────────────────────────────────────────────────────

#[test]
fn test_button_is_pressed_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&button(), "is_pressed", &[]).is_some());
}

#[test]
fn test_button_is_pressed_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&button(), "is_pressed", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "is_pressed should use self.base(): {:?}", r.expression
    );
}

// ── LineEdit: set_placeholder ─────────────────────────────────────────────────

#[test]
fn test_lineedit_set_placeholder_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&lineedit(), "set_placeholder", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_lineedit_set_placeholder_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&lineedit(), "set_placeholder", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "set_placeholder should use base_mut(): {:?}", r.expression
    );
}

// ── LineEdit: get_placeholder ─────────────────────────────────────────────────

#[test]
fn test_lineedit_get_placeholder_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&lineedit(), "get_placeholder", &[]).is_some()
    );
}

#[test]
fn test_lineedit_get_placeholder_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&lineedit(), "get_placeholder", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "get_placeholder should use self.base(): {:?}", r.expression
    );
}

// ── LineEdit: select_all ──────────────────────────────────────────────────────

#[test]
fn test_lineedit_select_all_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&lineedit(), "select_all", &[]).is_some());
}

#[test]
fn test_lineedit_select_all_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&lineedit(), "select_all", &[])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "select_all should use base_mut(): {:?}", r.expression
    );
}

// ── TextEdit: set_editable ────────────────────────────────────────────────────

#[test]
fn test_textedit_set_editable_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&textedit(), "set_editable", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_textedit_set_editable_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&textedit(), "set_editable", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "set_editable should use base_mut(): {:?}", r.expression
    );
}

// ── TextEdit: is_editable ─────────────────────────────────────────────────────

#[test]
fn test_textedit_is_editable_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&textedit(), "is_editable", &[]).is_some());
}

#[test]
fn test_textedit_is_editable_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&textedit(), "is_editable", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "is_editable should use self.base(): {:?}", r.expression
    );
}

// ── ProgressBar: set_value ────────────────────────────────────────────────────

#[test]
fn test_progressbar_set_value_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&progressbar(), "set_value", &[InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_progressbar_set_value_uses_base_mut() {
    let r = RustGdextApiMap
        .map_method_call(&progressbar(), "set_value", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("base_mut()"),
        "set_value should use base_mut(): {:?}", r.expression
    );
}

// ── HSlider: get_value ────────────────────────────────────────────────────────

#[test]
fn test_hslider_get_value_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&hslider(), "get_value", &[]).is_some());
}

#[test]
fn test_hslider_get_value_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&hslider(), "get_value", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("base_mut()"),
        "get_value should use self.base(): {:?}", r.expression
    );
}

// ── CheckBox: set_pressed ─────────────────────────────────────────────────────

#[test]
fn test_checkbox_set_pressed_returns_some() {
    // CheckBox inherits from Button — same mapping
    assert!(
        RustGdextApiMap
            .map_method_call(&checkbox(), "set_pressed", &[InferredType::Bool])
            .is_some()
    );
}

// ── no required imports ───────────────────────────────────────────────────────

#[test]
fn test_button_widget_methods_have_no_required_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("is_disabled", &[]),
        ("is_pressed",  &[]),
    ];
    for (method, args) in cases {
        let r = RustGdextApiMap
            .map_method_call(&button(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Button"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}
