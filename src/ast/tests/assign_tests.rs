use super::*;

#[test]
fn test_assign_stmt_fields() {
    let s = AssignStmt { target: name_expr("x"), value: int_expr(10) };
    assert!(matches!(s.target.kind, ExprKind::Name(_)));
    assert!(matches!(s.value.kind, ExprKind::IntLit(10)));
}

#[test]
fn test_assign_stmt_attribute_target() {
    let target = Expr {
        span: sp(),
        inferred_type: None,
        kind: ExprKind::Attribute(Box::new(name_expr("self")), spd("health".to_string())),
    };
    let s = AssignStmt { target, value: int_expr(100) };
    assert!(matches!(s.target.kind, ExprKind::Attribute(_, _)));
}

// TEST-3: subscript assignment target (arr[0] = val)
#[test]
fn test_assign_stmt_subscript_target() {
    let target = Expr {
        span: sp(),
        inferred_type: None,
        kind: ExprKind::Subscript(Box::new(name_expr("arr")), Box::new(int_expr(0))),
    };
    let s = AssignStmt { target, value: name_expr("val") };
    assert!(matches!(s.target.kind, ExprKind::Subscript(_, _)));
}

#[test]
fn test_assign_stmt_debug_clone_eq() {
    let s = AssignStmt { target: name_expr("a"), value: int_expr(0) };
    let c = s.clone();
    assert_eq!(s, c);
    let _ = format!("{s:?}");
}

#[test]
fn test_aug_assign_stmt_op_stored() {
    let s = AugAssignStmt { target: name_expr("x"), op: AugAssignOp::Add, value: int_expr(1) };
    assert_eq!(s.op, AugAssignOp::Add);
}

#[test]
fn test_aug_assign_all_ten_ops_constructible() {
    let ops = [
        AugAssignOp::Add, AugAssignOp::Sub, AugAssignOp::Mul,
        AugAssignOp::Div, AugAssignOp::Mod,
        AugAssignOp::BitAnd, AugAssignOp::BitOr, AugAssignOp::BitXor,
        AugAssignOp::Shl, AugAssignOp::Shr,
    ];
    for op in ops {
        let s = AugAssignStmt { target: name_expr("v"), op: op.clone(), value: int_expr(2) };
        assert_eq!(s.op, op);
    }
}

#[test]
fn test_aug_assign_op_debug_clone_eq() {
    let op = AugAssignOp::Mul;
    let c = op.clone();
    assert_eq!(op, c);
    let _ = format!("{op:?}");
}

#[test]
fn test_aug_assign_ops_distinct() {
    assert_ne!(AugAssignOp::Add, AugAssignOp::Sub);
    assert_ne!(AugAssignOp::Shl, AugAssignOp::Shr);
    assert_ne!(AugAssignOp::BitAnd, AugAssignOp::BitOr);
    assert_ne!(AugAssignOp::Div, AugAssignOp::Mod);
}
