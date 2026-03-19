use super::*;

#[test]
fn test_while_stmt_basic() {
    let s = WhileStmt { condition: bool_expr(true), body: vec![pass_stmt()] };
    assert!(!s.body.is_empty());
}

#[test]
fn test_while_stmt_empty_body() {
    let s = WhileStmt { condition: bool_expr(false), body: vec![] };
    assert!(s.body.is_empty());
}

#[test]
fn test_while_stmt_condition_stored() {
    let s = WhileStmt { condition: name_expr("running"), body: vec![] };
    assert!(matches!(s.condition.kind, ExprKind::Name(_)));
}

#[test]
fn test_while_stmt_debug_clone_eq() {
    let s = WhileStmt { condition: bool_expr(false), body: vec![] };
    let c = s.clone();
    assert_eq!(s, c);
    let _ = format!("{s:?}");
}
