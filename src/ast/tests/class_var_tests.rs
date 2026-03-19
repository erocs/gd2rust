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
    };
    let c = cv.clone();
    assert_eq!(cv, c);
    let _ = format!("{cv:?}");
}
