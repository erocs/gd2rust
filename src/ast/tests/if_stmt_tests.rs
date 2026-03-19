use super::*;

#[test]
fn test_if_stmt_minimal_no_elif_no_else() {
    let stmt = IfStmt {
        condition: bool_expr(true),
        then_body: vec![pass_stmt()],
        elif_branches: vec![],
        else_body: None,
    };
    assert!(stmt.elif_branches.is_empty());
    assert!(stmt.else_body.is_none());
}

#[test]
fn test_if_stmt_with_else() {
    let stmt = IfStmt {
        condition: bool_expr(true),
        then_body: vec![pass_stmt()],
        elif_branches: vec![],
        else_body: Some(vec![pass_stmt()]),
    };
    assert!(stmt.else_body.is_some());
    assert_eq!(stmt.else_body.as_ref().unwrap().len(), 1);
}

#[test]
fn test_if_stmt_with_elif_branch() {
    let elif = ElifBranch { span: sp(), condition: bool_expr(false), body: vec![pass_stmt()] };
    let stmt = IfStmt {
        condition: bool_expr(true),
        then_body: vec![pass_stmt()],
        elif_branches: vec![elif],
        else_body: None,
    };
    assert_eq!(stmt.elif_branches.len(), 1);
}

#[test]
fn test_if_stmt_multiple_elif_and_else() {
    let elif1 = ElifBranch { span: sp(), condition: name_expr("a"), body: vec![pass_stmt()] };
    let elif2 = ElifBranch { span: sp(), condition: name_expr("b"), body: vec![pass_stmt()] };
    let stmt = IfStmt {
        condition: name_expr("c"),
        then_body: vec![pass_stmt()],
        elif_branches: vec![elif1, elif2],
        else_body: Some(vec![pass_stmt()]),
    };
    assert_eq!(stmt.elif_branches.len(), 2);
    assert!(stmt.else_body.is_some());
}

#[test]
fn test_elif_branch_stores_condition() {
    let elif = ElifBranch {
        span: sp(),
        condition: name_expr("flag"),
        body: vec![pass_stmt()],
    };
    assert!(matches!(elif.condition.kind, ExprKind::Name(_)));
}

#[test]
fn test_if_stmt_debug_clone_eq() {
    let stmt = IfStmt {
        condition: bool_expr(true),
        then_body: vec![],
        elif_branches: vec![],
        else_body: None,
    };
    let c = stmt.clone();
    assert_eq!(stmt, c);
    let _ = format!("{stmt:?}");
}
