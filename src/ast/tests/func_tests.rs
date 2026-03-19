use super::*;

fn minimal_func(name: &str) -> Func {
    Func {
        span: sp(),
        name: spd(name.to_string()),
        params: vec![],
        return_type: None,
        body: vec![],
        is_static: false,
        is_coroutine: false,
        is_virtual: false,
        virtual_trait: None,
        inferred_return_type: None,
    }
}

#[test]
fn test_func_defaults_are_false_and_none() {
    let f = minimal_func("update");
    assert!(!f.is_static);
    assert!(!f.is_coroutine);
    assert!(!f.is_virtual);
    assert!(f.virtual_trait.is_none());
    assert!(f.inferred_return_type.is_none());
    assert!(f.return_type.is_none());
    assert!(f.params.is_empty());
    assert!(f.body.is_empty());
}

#[test]
fn test_func_is_static_flag() {
    let mut f = minimal_func("create");
    f.is_static = true;
    assert!(f.is_static);
}

#[test]
fn test_func_is_coroutine_flag() {
    let mut f = minimal_func("load_data");
    f.is_coroutine = true;
    assert!(f.is_coroutine);
}

#[test]
fn test_func_is_virtual_with_trait_name() {
    let mut f = minimal_func("_ready");
    f.is_virtual = true;
    f.virtual_trait = Some("INode".to_string());
    assert!(f.is_virtual);
    assert_eq!(f.virtual_trait.as_deref(), Some("INode"));
}

#[test]
fn test_func_inferred_return_type_settable() {
    let mut f = minimal_func("get_hp");
    f.inferred_return_type = Some(InferredType::Int);
    assert_eq!(f.inferred_return_type, Some(InferredType::Int));
}

#[test]
fn test_func_with_return_type_expr() {
    let mut f = minimal_func("get_name");
    f.return_type = Some(TypeExpr::Named(spd("String".to_string())));
    assert_eq!(f.return_type.as_ref().unwrap().name(), "String");
}

#[test]
fn test_func_with_params() {
    let param = Param {
        span: sp(),
        name: spd("amount".to_string()),
        type_hint: Some(TypeExpr::Named(spd("int".to_string()))),
        default_value: None,
        inferred_type: None,
    };
    let mut f = minimal_func("take_damage");
    f.params = vec![param];
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.params[0].name.value, "amount");
}

#[test]
fn test_func_with_body() {
    let mut f = minimal_func("do_thing");
    f.body = vec![pass_stmt()];
    assert_eq!(f.body.len(), 1);
}

#[test]
fn test_func_debug_clone_eq() {
    let f = minimal_func("foo");
    let c = f.clone();
    assert_eq!(f, c);
    let _ = format!("{f:?}");
}

// TEST-7: coherent Func where body contains Await and is_coroutine is true
#[test]
fn test_func_body_with_await_marks_coroutine_scenario() {
    let await_expr = Expr {
        span: sp(),
        inferred_type: None,
        kind: ExprKind::Await(Box::new(name_expr("signal_timeout"))),
    };
    let await_stmt = Stmt { span: sp(), kind: StmtKind::ExprStmt(await_expr) };
    let mut f = minimal_func("load_data");
    f.body = vec![await_stmt];
    f.is_coroutine = true;

    assert!(f.is_coroutine);
    assert_eq!(f.body.len(), 1);
    assert!(matches!(f.body[0].kind, StmtKind::ExprStmt(_)));
    if let StmtKind::ExprStmt(ref e) = f.body[0].kind {
        assert!(matches!(e.kind, ExprKind::Await(_)));
    }
}
