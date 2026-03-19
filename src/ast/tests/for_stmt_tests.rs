use super::*;

#[test]
fn test_for_stmt_no_type_hint() {
    let s = ForStmt {
        variable: spd("i".to_string()),
        type_hint: None,
        iterable: name_expr("items"),
        body: vec![pass_stmt()],
    };
    assert_eq!(s.variable.value, "i");
    assert!(s.type_hint.is_none());
}

#[test]
fn test_for_stmt_with_type_hint() {
    let s = ForStmt {
        variable: spd("item".to_string()),
        type_hint: Some(TypeExpr::Named(spd("Node".to_string()))),
        iterable: name_expr("nodes"),
        body: vec![pass_stmt()],
    };
    assert_eq!(s.type_hint.as_ref().unwrap().name(), "Node");
}

#[test]
fn test_for_stmt_body_accessible() {
    let s = ForStmt {
        variable: spd("x".to_string()),
        type_hint: None,
        iterable: name_expr("range"),
        body: vec![pass_stmt(), pass_stmt()],
    };
    assert_eq!(s.body.len(), 2);
}

#[test]
fn test_for_stmt_debug_clone_eq() {
    let s = ForStmt {
        variable: spd("n".to_string()),
        type_hint: None,
        iterable: name_expr("list"),
        body: vec![],
    };
    let c = s.clone();
    assert_eq!(s, c);
    let _ = format!("{s:?}");
}
