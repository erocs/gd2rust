use super::*;

#[test]
fn test_var_decl_minimal_all_none() {
    let v = VarDecl {
        name: spd("x".to_string()),
        type_hint: None,
        initializer: None,
        is_inferred: false,
        inferred_type: None,
    };
    assert_eq!(v.name.value, "x");
    assert!(v.type_hint.is_none());
    assert!(v.initializer.is_none());
    assert!(!v.is_inferred);
    assert!(v.inferred_type.is_none());
}

#[test]
fn test_var_decl_with_type_and_initializer() {
    let v = VarDecl {
        name: spd("count".to_string()),
        type_hint: Some(TypeExpr::Named(spd("int".to_string()))),
        initializer: Some(int_expr(0)),
        is_inferred: false,
        inferred_type: None,
    };
    assert_eq!(v.type_hint.as_ref().unwrap().name(), "int");
    assert!(v.initializer.is_some());
}

#[test]
fn test_var_decl_inferred_form_walrus() {
    // var speed := 200.0
    let v = VarDecl {
        name: spd("speed".to_string()),
        type_hint: None,
        initializer: Some(Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::FloatLit(200.0),
        }),
        is_inferred: true,
        inferred_type: None,
    };
    assert!(v.is_inferred);
    assert!(v.type_hint.is_none());
    assert!(v.initializer.is_some());
}

#[test]
fn test_var_decl_typed_no_initializer() {
    // var x: int  (no default)
    let v = VarDecl {
        name: spd("x".to_string()),
        type_hint: Some(TypeExpr::Named(spd("int".to_string()))),
        initializer: None,
        is_inferred: false,
        inferred_type: None,
    };
    assert!(v.type_hint.is_some());
    assert!(v.initializer.is_none());
    assert!(!v.is_inferred);
}

#[test]
fn test_var_decl_inferred_type_settable() {
    let mut v = VarDecl {
        name: spd("n".to_string()),
        type_hint: None,
        initializer: None,
        is_inferred: false,
        inferred_type: None,
    };
    v.inferred_type = Some(InferredType::Bool);
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

#[test]
fn test_var_decl_debug_clone_eq() {
    let v = VarDecl {
        name: spd("x".to_string()),
        type_hint: None,
        initializer: None,
        is_inferred: false,
        inferred_type: None,
    };
    let c = v.clone();
    assert_eq!(v, c);
    let _ = format!("{v:?}");
}
