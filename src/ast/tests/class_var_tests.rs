use super::*;

#[test]
fn test_class_var_minimal_fields_all_none() {
    let cv = ClassVar {
        span: sp(),
        name: spd("health".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(cv.type_hint.is_none());
    assert!(cv.default_value.is_none());
    assert!(cv.annotations.is_empty());
    assert!(cv.inferred_type.is_none());
}

#[test]
fn test_class_var_name_stored() {
    let cv = ClassVar {
        span: sp(),
        name: spd("speed".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert_eq!(cv.name.value, "speed");
}

#[test]
fn test_class_var_with_type_hint() {
    let cv = ClassVar {
        span: sp(),
        name: spd("speed".to_string()),
        type_hint: Some(TypeExpr::Named(spd("float".to_string()))),
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(cv.type_hint.is_some());
    assert_eq!(cv.type_hint.as_ref().unwrap().name(), "float");
}

#[test]
fn test_class_var_with_default_value() {
    let cv = ClassVar {
        span: sp(),
        name: spd("score".to_string()),
        type_hint: None,
        default_value: Some(int_expr(0)),
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(cv.default_value.is_some());
}

#[test]
fn test_class_var_with_annotations() {
    let cv = ClassVar {
        span: sp(),
        name: spd("value".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![Annotation::Export, Annotation::OnReady],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert_eq!(cv.annotations.len(), 2);
}

#[test]
fn test_class_var_inferred_type_none_initially() {
    let cv = ClassVar {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(cv.inferred_type.is_none());
}

#[test]
fn test_class_var_inferred_type_can_be_set() {
    let mut cv = ClassVar {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    cv.inferred_type = Some(InferredType::Int);
    assert_eq!(cv.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_class_var_debug_clone_eq() {
    let cv = ClassVar {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    let c = cv.clone();
    assert_eq!(cv, c);
    let _ = format!("{cv:?}");
}

// ── Phase 3 tests ─────────────────────────────────────────────────────────────

#[test]
fn test_classvar_has_is_static_field() {
    // is_static must default to false (static vars are uncommon).
    // This test will fail to compile until `pub is_static: bool` is added to `ast::ClassVar`.
    let cv = ClassVar {
        span: sp(),
        name: spd("count".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(!cv.is_static, "expected is_static to default to false");
}

#[test]
fn test_classvar_is_static_can_be_true() {
    let cv = ClassVar {
        span: sp(),
        name: spd("counter".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: true,
        getter: None,
        setter: None,
    };
    assert!(cv.is_static, "expected is_static to be settable to true");
}

// ── Phase 5 tests ─────────────────────────────────────────────────────────────

#[test]
fn test_classvar_getter_is_none_by_default() {
    let cv = ClassVar {
        span: sp(),
        name: spd("hp".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(cv.getter.is_none(), "getter must default to None");
}

#[test]
fn test_classvar_setter_is_none_by_default() {
    let cv = ClassVar {
        span: sp(),
        name: spd("hp".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    };
    assert!(cv.setter.is_none(), "setter must default to None");
}

#[test]
fn test_classvar_getter_can_be_set() {
    let cv = ClassVar {
        span: sp(),
        name: spd("hp".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: Some(vec![]),
        setter: None,
    };
    assert!(cv.getter.is_some(), "getter should be settable");
}

#[test]
fn test_classvar_setter_can_be_set() {
    let cv = ClassVar {
        span: sp(),
        name: spd("hp".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: Some(("val".to_string(), vec![])),
    };
    assert!(cv.setter.is_some(), "setter should be settable");
    let (param, _body) = cv.setter.as_ref().unwrap();
    assert_eq!(param, "val");
}
