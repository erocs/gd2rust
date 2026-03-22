use super::*;

fn label() -> InferredType {
    InferredType::Class("Label".into())
}

fn rich_text_label() -> InferredType {
    InferredType::Class("RichTextLabel".into())
}

fn sprite2d() -> InferredType {
    InferredType::Class("Sprite2D".into())
}

// ── set_text ──────────────────────────────────────────────────────────────────

#[test]
fn test_label_set_text_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&label(), "set_text", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_label_set_text_expression_contains_set_text() {
    let r = RustGdextApiMap
        .map_method_call(&label(), "set_text", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("set_text"),
        "expected 'set_text' in: {:?}", r.expression
    );
}

#[test]
fn test_label_set_text_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&label(), "set_text", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_text must use self.base_mut(): {:?}", r.expression
    );
}

// ── get_text ──────────────────────────────────────────────────────────────────

#[test]
fn test_label_get_text_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&label(), "get_text", &[]).is_some());
}

#[test]
fn test_label_get_text_expression_contains_get_text() {
    let r = RustGdextApiMap.map_method_call(&label(), "get_text", &[]).unwrap();
    assert!(
        r.expression.contains("get_text"),
        "expected 'get_text' in: {:?}", r.expression
    );
}

#[test]
fn test_label_get_text_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&label(), "get_text", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_text is non-mutating: {:?}", r.expression
    );
}

// ── append_text (RichTextLabel) ───────────────────────────────────────────────

#[test]
fn test_rich_text_label_append_text_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&rich_text_label(), "append_text", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_rich_text_label_append_text_expression_contains_append_text() {
    let r = RustGdextApiMap
        .map_method_call(&rich_text_label(), "append_text", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("append_text"),
        "expected 'append_text' in: {:?}", r.expression
    );
}

// ── clear (RichTextLabel) ─────────────────────────────────────────────────────

#[test]
fn test_rich_text_label_clear_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&rich_text_label(), "clear", &[]).is_some());
}

#[test]
fn test_rich_text_label_clear_expression_contains_clear() {
    let r = RustGdextApiMap.map_method_call(&rich_text_label(), "clear", &[]).unwrap();
    assert!(
        r.expression.contains("clear"),
        "expected 'clear' in: {:?}", r.expression
    );
}

#[test]
fn test_rich_text_label_clear_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&rich_text_label(), "clear", &[]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "clear must use self.base_mut(): {:?}", r.expression
    );
}

// ── show / hide (CanvasItem) ──────────────────────────────────────────────────

#[test]
fn test_label_show_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&label(), "show", &[]).is_some());
}

#[test]
fn test_label_show_expression_contains_show() {
    let r = RustGdextApiMap.map_method_call(&label(), "show", &[]).unwrap();
    assert!(
        r.expression.contains("show"),
        "expected 'show' in: {:?}", r.expression
    );
}

#[test]
fn test_label_show_uses_mutable_base() {
    let r = RustGdextApiMap.map_method_call(&label(), "show", &[]).unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "show must use self.base_mut(): {:?}", r.expression
    );
}

#[test]
fn test_label_hide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&label(), "hide", &[]).is_some());
}

#[test]
fn test_label_hide_expression_contains_hide() {
    let r = RustGdextApiMap.map_method_call(&label(), "hide", &[]).unwrap();
    assert!(
        r.expression.contains("hide"),
        "expected 'hide' in: {:?}", r.expression
    );
}

// ── set_visible / is_visible (CanvasItem) ────────────────────────────────────

#[test]
fn test_label_set_visible_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&label(), "set_visible", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_label_set_visible_expression_contains_set_visible() {
    let r = RustGdextApiMap
        .map_method_call(&label(), "set_visible", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("set_visible"),
        "expected 'set_visible' in: {:?}", r.expression
    );
}

#[test]
fn test_label_is_visible_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&label(), "is_visible", &[]).is_some());
}

#[test]
fn test_label_is_visible_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&label(), "is_visible", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "is_visible is non-mutating: {:?}", r.expression
    );
}

// ── Sprite2D also dispatches these methods (shared CanvasItem surface) ────────

#[test]
fn test_sprite2d_show_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&sprite2d(), "show", &[]).is_some());
}

#[test]
fn test_sprite2d_hide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&sprite2d(), "hide", &[]).is_some());
}

#[test]
fn test_sprite2d_set_visible_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&sprite2d(), "set_visible", &[InferredType::Bool])
            .is_some()
    );
}

// ── no spurious imports ───────────────────────────────────────────────────────

#[test]
fn test_label_ui_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("get_text", &[]),
        ("show",     &[]),
        ("hide",     &[]),
        ("is_visible", &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&label(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for Label"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}
