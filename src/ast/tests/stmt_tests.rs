use super::*;

#[test]
fn test_stmt_pass() {
    let s = Stmt { span: sp(), kind: StmtKind::Pass };
    assert!(matches!(s.kind, StmtKind::Pass));
}

#[test]
fn test_stmt_break() {
    let s = Stmt { span: sp(), kind: StmtKind::Break };
    assert!(matches!(s.kind, StmtKind::Break));
}

#[test]
fn test_stmt_continue() {
    let s = Stmt { span: sp(), kind: StmtKind::Continue };
    assert!(matches!(s.kind, StmtKind::Continue));
}

#[test]
fn test_stmt_return_none() {
    let s = Stmt { span: sp(), kind: StmtKind::Return(None) };
    if let StmtKind::Return(e) = &s.kind {
        assert!(e.is_none());
    }
}

#[test]
fn test_stmt_return_some() {
    let s = Stmt { span: sp(), kind: StmtKind::Return(Some(int_expr(42))) };
    if let StmtKind::Return(Some(e)) = &s.kind {
        assert!(matches!(e.kind, ExprKind::IntLit(42)));
    } else {
        panic!("expected Return(Some)");
    }
}

#[test]
fn test_stmt_expr_stmt() {
    let call = Expr {
        span: sp(),
        inferred_type: None,
        kind: ExprKind::Call {
            callee: Box::new(name_expr("print")),
            args: vec![
                Expr { span: sp(), inferred_type: None, kind: ExprKind::StringLit("hi".to_string()) },
            ],
            kwargs: vec![],
        },
    };
    let s = Stmt { span: sp(), kind: StmtKind::ExprStmt(call) };
    assert!(matches!(s.kind, StmtKind::ExprStmt(_)));
}

#[test]
fn test_stmt_assign() {
    let s = Stmt {
        span: sp(),
        kind: StmtKind::Assign(AssignStmt { target: name_expr("x"), value: int_expr(5) }),
    };
    assert!(matches!(s.kind, StmtKind::Assign(_)));
}

#[test]
fn test_stmt_aug_assign() {
    let s = Stmt {
        span: sp(),
        kind: StmtKind::AugAssign(AugAssignStmt {
            target: name_expr("score"),
            op: AugAssignOp::Add,
            value: int_expr(1),
        }),
    };
    assert!(matches!(s.kind, StmtKind::AugAssign(_)));
}

#[test]
fn test_stmt_var_decl() {
    let s = Stmt {
        span: sp(),
        kind: StmtKind::VarDecl(VarDecl {
            name: spd("count".to_string()),
            type_hint: None,
            initializer: Some(int_expr(0)),
            is_inferred: false,
            inferred_type: None,
        }),
    };
    assert!(matches!(s.kind, StmtKind::VarDecl(_)));
}

#[test]
fn test_stmt_if_variant() {
    let if_stmt = IfStmt {
        condition: bool_expr(true),
        then_body: vec![],
        elif_branches: vec![],
        else_body: None,
    };
    let s = Stmt { span: sp(), kind: StmtKind::If(if_stmt) };
    assert!(matches!(s.kind, StmtKind::If(_)));
}

#[test]
fn test_stmt_for_variant() {
    let for_stmt = ForStmt {
        variable: spd("i".to_string()),
        type_hint: None,
        iterable: name_expr("items"),
        body: vec![],
    };
    let s = Stmt { span: sp(), kind: StmtKind::For(for_stmt) };
    assert!(matches!(s.kind, StmtKind::For(_)));
}

#[test]
fn test_stmt_while_variant() {
    let while_stmt = WhileStmt { condition: bool_expr(true), body: vec![] };
    let s = Stmt { span: sp(), kind: StmtKind::While(while_stmt) };
    assert!(matches!(s.kind, StmtKind::While(_)));
}

#[test]
fn test_stmt_match_variant() {
    let match_stmt = MatchStmt { value: name_expr("x"), arms: vec![] };
    let s = Stmt { span: sp(), kind: StmtKind::Match(match_stmt) };
    assert!(matches!(s.kind, StmtKind::Match(_)));
}

#[test]
fn test_stmt_debug_clone_eq() {
    let s = pass_stmt();
    let c = s.clone();
    assert_eq!(s, c);
    let _ = format!("{s:?}");
}
