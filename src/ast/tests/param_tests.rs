use super::*;

#[test]
fn test_param_minimal_all_none() {
    let p = Param {
        span: sp(),
        name: spd("delta".to_string()),
        type_hint: None,
        default_value: None,
        inferred_type: None,
    };
    assert_eq!(p.name.value, "delta");
    assert!(p.type_hint.is_none());
    assert!(p.default_value.is_none());
    assert!(p.inferred_type.is_none());
}

#[test]
fn test_param_with_type_hint() {
    let p = Param {
        span: sp(),
        name: spd("speed".to_string()),
        type_hint: Some(TypeExpr::Named(spd("float".to_string()))),
        default_value: None,
        inferred_type: None,
    };
    assert_eq!(p.type_hint.as_ref().unwrap().name(), "float");
}

#[test]
fn test_param_with_default_value() {
    let p = Param {
        span: sp(),
        name: spd("count".to_string()),
        type_hint: None,
        default_value: Some(int_expr(1)),
        inferred_type: None,
    };
    assert!(p.default_value.is_some());
}

#[test]
fn test_param_inferred_type_settable() {
    let mut p = Param {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        inferred_type: None,
    };
    p.inferred_type = Some(InferredType::Float);
    assert_eq!(p.inferred_type, Some(InferredType::Float));
}

#[test]
fn test_param_debug_clone_eq() {
    let p = Param {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        inferred_type: None,
    };
    let c = p.clone();
    assert_eq!(p, c);
    let _ = format!("{p:?}");
}
