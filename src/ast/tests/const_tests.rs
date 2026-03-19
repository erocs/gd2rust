use super::*;

#[test]
fn test_const_no_type_hint() {
    let c = Const {
        span: sp(),
        name: spd("MAX_HP".to_string()),
        type_hint: None,
        value: int_expr(100),
        inferred_type: None,
    };
    assert_eq!(c.name.value, "MAX_HP");
    assert!(c.type_hint.is_none());
    assert!(c.inferred_type.is_none());
}

#[test]
fn test_const_with_type_hint() {
    let c = Const {
        span: sp(),
        name: spd("PI".to_string()),
        type_hint: Some(TypeExpr::Named(spd("float".to_string()))),
        value: Expr { span: sp(), inferred_type: None, kind: ExprKind::FloatLit(3.14159) },
        inferred_type: None,
    };
    assert_eq!(c.type_hint.as_ref().unwrap().name(), "float");
}

#[test]
fn test_const_string_value() {
    let c = Const {
        span: sp(),
        name: spd("GAME_NAME".to_string()),
        type_hint: None,
        value: Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::StringLit("My Game".to_string()),
        },
        inferred_type: None,
    };
    assert!(matches!(c.value.kind, ExprKind::StringLit(_)));
}

#[test]
fn test_const_inferred_type_settable() {
    let mut c = Const {
        span: sp(),
        name: spd("SPEED".to_string()),
        type_hint: None,
        value: int_expr(200),
        inferred_type: None,
    };
    c.inferred_type = Some(InferredType::Int);
    assert_eq!(c.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_const_debug_clone_eq() {
    let c = Const {
        span: sp(),
        name: spd("X".to_string()),
        type_hint: None,
        value: int_expr(1),
        inferred_type: None,
    };
    let cl = c.clone();
    assert_eq!(c, cl);
    let _ = format!("{c:?}");
}
