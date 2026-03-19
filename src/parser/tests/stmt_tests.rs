use super::*;

fn body(source: &str) -> Vec<ast::Stmt> {
    first_func(source).body
}

// ── Pass / Break / Continue ──────────────────────────────────────────────

#[test]
fn test_stmt_pass() {
    let stmts = body("func f():\n    pass\n");
    assert!(matches!(stmts[0].kind, StmtKind::Pass));
}

#[test]
fn test_stmt_break_in_while() {
    let f = first_func("func f():\n    while true:\n        break\n");
    let while_stmt = match &f.body[0].kind {
        StmtKind::While(w) => w,
        _ => panic!("expected While"),
    };
    assert!(matches!(while_stmt.body[0].kind, StmtKind::Break));
}

#[test]
fn test_stmt_continue_in_for() {
    let f = first_func("func f(arr: Array):\n    for x in arr:\n        continue\n");
    let for_stmt = match &f.body[0].kind {
        StmtKind::For(s) => s,
        _ => panic!("expected For"),
    };
    assert!(matches!(for_stmt.body[0].kind, StmtKind::Continue));
}

// ── Return ───────────────────────────────────────────────────────────────

#[test]
fn test_stmt_return_void() {
    let stmts = body("func f():\n    return\n");
    assert!(matches!(stmts[0].kind, StmtKind::Return(None)));
}

#[test]
fn test_stmt_return_value() {
    let stmts = body("func f() -> int:\n    return 42\n");
    match &stmts[0].kind {
        StmtKind::Return(Some(expr)) => {
            assert!(matches!(expr.kind, ExprKind::IntLit(42)));
        }
        _ => panic!("expected Return(Some(_))"),
    }
}

// ── VarDecl ──────────────────────────────────────────────────────────────

#[test]
fn test_var_decl_name() {
    let stmts = body("func f():\n    var x: int = 0\n");
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => assert_eq!(v.name.value, "x"),
        _ => panic!("expected VarDecl"),
    }
}

#[test]
fn test_var_decl_typed() {
    let stmts = body("func f():\n    var x: int = 0\n");
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => {
            assert!(matches!(v.type_hint, Some(TypeExpr::Named(ref s)) if s.value == "int"))
        }
        _ => panic!("expected VarDecl"),
    }
}

#[test]
fn test_var_decl_with_initializer() {
    let stmts = body("func f():\n    var n: int = 5\n");
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => {
            assert!(v.initializer.is_some());
            assert!(!v.is_inferred);
        }
        _ => panic!("expected VarDecl"),
    }
}

#[test]
fn test_var_decl_inferred_walrus() {
    let stmts = body("func f():\n    var x := 42\n");
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => {
            assert!(v.is_inferred);
            assert!(v.initializer.is_some());
        }
        _ => panic!("expected VarDecl"),
    }
}

#[test]
fn test_var_decl_no_initializer() {
    let stmts = body("func f():\n    var x: int\n");
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => {
            assert!(v.initializer.is_none());
            assert!(!v.is_inferred);
        }
        _ => panic!("expected VarDecl"),
    }
}

#[test]
fn test_var_decl_inferred_type_none_after_parse() {
    let stmts = body("func f():\n    var x := 1\n");
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => assert!(v.inferred_type.is_none()),
        _ => panic!("expected VarDecl"),
    }
}

// ── Assign ───────────────────────────────────────────────────────────────

#[test]
fn test_assign_simple() {
    let stmts = body("func f():\n    x = 1\n");
    match &stmts[0].kind {
        StmtKind::Assign(a) => {
            assert!(matches!(a.target.kind, ExprKind::Name(ref n) if n == "x"));
            assert!(matches!(a.value.kind, ExprKind::IntLit(1)));
        }
        _ => panic!("expected Assign"),
    }
}

#[test]
fn test_assign_attribute() {
    let stmts = body("func f():\n    self.hp = 50\n");
    match &stmts[0].kind {
        StmtKind::Assign(a) => {
            assert!(matches!(a.target.kind, ExprKind::Attribute(_, _)));
        }
        _ => panic!("expected Assign"),
    }
}

// ── AugAssign ────────────────────────────────────────────────────────────

#[test]
fn test_augassign_add() {
    let stmts = body("func f():\n    x += 1\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Add),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_sub() {
    let stmts = body("func f():\n    x -= 1\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Sub),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_mul() {
    let stmts = body("func f():\n    x *= 2\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Mul),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_div() {
    let stmts = body("func f():\n    x /= 2\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Div),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_mod() {
    let stmts = body("func f():\n    x %= 3\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Mod),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_bitand() {
    let stmts = body("func f():\n    x &= 0xFF\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::BitAnd),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_bitor() {
    let stmts = body("func f():\n    x |= 0x01\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::BitOr),
        _ => panic!("expected AugAssign"),
    }
}

#[test]
fn test_augassign_bitxor() {
    let stmts = body("func f():\n    x ^= 0x10\n");
    match &stmts[0].kind {
        StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::BitXor),
        _ => panic!("expected AugAssign"),
    }
}

// ── If / Elif / Else ─────────────────────────────────────────────────────

#[test]
fn test_if_simple() {
    let stmts = body("func f(a: bool):\n    if a:\n        pass\n");
    match &stmts[0].kind {
        StmtKind::If(s) => {
            assert!(s.elif_branches.is_empty());
            assert!(s.else_body.is_none());
        }
        _ => panic!("expected If"),
    }
}

#[test]
fn test_if_elif_else() {
    let stmts = body(
        "func f(a: bool, b: bool):\n    if a:\n        pass\n    elif b:\n        pass\n    else:\n        pass\n",
    );
    match &stmts[0].kind {
        StmtKind::If(s) => {
            assert_eq!(s.elif_branches.len(), 1);
            assert!(s.else_body.is_some());
        }
        _ => panic!("expected If"),
    }
}

#[test]
fn test_if_multiple_elif() {
    let stmts = body(
        "func f(x: int):\n    if x == 1:\n        pass\n    elif x == 2:\n        pass\n    elif x == 3:\n        pass\n",
    );
    match &stmts[0].kind {
        StmtKind::If(s) => assert_eq!(s.elif_branches.len(), 2),
        _ => panic!("expected If"),
    }
}

#[test]
fn test_if_then_body() {
    let stmts = body(
        "func f(a: bool):\n    if a:\n        var x := 1\n        var y := 2\n",
    );
    match &stmts[0].kind {
        StmtKind::If(s) => assert_eq!(s.then_body.len(), 2),
        _ => panic!("expected If"),
    }
}

// ── For ──────────────────────────────────────────────────────────────────

#[test]
fn test_for_variable_name() {
    let stmts = body("func f(arr: Array):\n    for item in arr:\n        pass\n");
    match &stmts[0].kind {
        StmtKind::For(s) => assert_eq!(s.variable.value, "item"),
        _ => panic!("expected For"),
    }
}

#[test]
fn test_for_no_type_hint() {
    let stmts = body("func f(arr: Array):\n    for x in arr:\n        pass\n");
    match &stmts[0].kind {
        StmtKind::For(s) => assert!(s.type_hint.is_none()),
        _ => panic!("expected For"),
    }
}

#[test]
fn test_for_with_type_hint() {
    let stmts = body("func f(arr: Array):\n    for x: int in arr:\n        pass\n");
    match &stmts[0].kind {
        StmtKind::For(s) => {
            assert!(matches!(
                s.type_hint,
                Some(TypeExpr::Named(ref t)) if t.value == "int"
            ));
        }
        _ => panic!("expected For"),
    }
}

#[test]
fn test_for_iterable_is_name() {
    let stmts = body("func f(items: Array):\n    for x in items:\n        pass\n");
    match &stmts[0].kind {
        StmtKind::For(s) => {
            assert!(matches!(s.iterable.kind, ExprKind::Name(ref n) if n == "items"));
        }
        _ => panic!("expected For"),
    }
}

// ── While ────────────────────────────────────────────────────────────────

#[test]
fn test_while_condition() {
    let stmts = body("func f():\n    while true:\n        pass\n");
    match &stmts[0].kind {
        StmtKind::While(s) => {
            assert!(matches!(s.condition.kind, ExprKind::BoolLit(true)));
        }
        _ => panic!("expected While"),
    }
}

#[test]
fn test_while_body() {
    let stmts = body("func f():\n    while true:\n        pass\n        break\n");
    match &stmts[0].kind {
        StmtKind::While(s) => assert_eq!(s.body.len(), 2),
        _ => panic!("expected While"),
    }
}

// ── Match ────────────────────────────────────────────────────────────────

#[test]
fn test_match_value() {
    let stmts = body("func f(state: int):\n    match state:\n        _:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(matches!(s.value.kind, ExprKind::Name(ref n) if n == "state"));
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_wildcard_pattern() {
    let stmts = body("func f(x: int):\n    match x:\n        _:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(matches!(s.arms[0].pattern, MatchPattern::Wildcard));
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_literal_pattern_int() {
    let stmts = body("func f(x: int):\n    match x:\n        1:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(matches!(
                s.arms[0].pattern,
                MatchPattern::Literal(ref e) if matches!(e.kind, ExprKind::IntLit(1))
            ));
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_binding_pattern() {
    let stmts = body("func f(x: int):\n    match x:\n        n:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(matches!(
                s.arms[0].pattern,
                MatchPattern::Binding { ref name, .. } if name.value == "n"
            ));
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_binding_inferred_type_none_after_parse() {
    let stmts = body("func f(x: int):\n    match x:\n        n:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            if let MatchPattern::Binding { inferred_type, .. } = &s.arms[0].pattern {
                assert!(inferred_type.is_none());
            } else {
                panic!("expected Binding pattern");
            }
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_array_pattern() {
    let stmts = body("func f(x: Array):\n    match x:\n        [a, b]:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(matches!(
                s.arms[0].pattern,
                MatchPattern::Array(ref elems) if elems.len() == 2
            ));
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_alternative_pattern() {
    let stmts = body("func f(x: int):\n    match x:\n        1, 2, 3:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(matches!(
                s.arms[0].pattern,
                MatchPattern::Alternative(ref alts) if alts.len() == 3
            ));
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_guard() {
    let stmts = body(
        "func f(x: int):\n    match x:\n        n when n > 0:\n            pass\n",
    );
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(s.arms[0].guard.is_some());
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_no_guard() {
    let stmts = body("func f(x: int):\n    match x:\n        _:\n            pass\n");
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            assert!(s.arms[0].guard.is_none());
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_multiple_arms() {
    let stmts = body(
        "func f(x: int):\n    match x:\n        1:\n            pass\n        2:\n            pass\n        _:\n            pass\n",
    );
    match &stmts[0].kind {
        StmtKind::Match(s) => assert_eq!(s.arms.len(), 3),
        _ => panic!("expected Match"),
    }
}

// ── Match EnumVariant pattern ─────────────────────────────────────────────

#[test]
fn test_match_enum_variant_pattern_fields() {
    // State.IDLE — parser must split into enum_name="State" and variant="IDLE"
    let stmts = body(
        "func f(x: int):\n    match x:\n        State.IDLE:\n            pass\n",
    );
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            if let MatchPattern::EnumVariant { enum_name, variant } = &s.arms[0].pattern {
                assert_eq!(enum_name.value, "State");
                assert_eq!(variant.value, "IDLE");
            } else {
                panic!("expected EnumVariant pattern, got {:?}", s.arms[0].pattern);
            }
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_enum_variant_enum_name_span_is_set() {
    let stmts = body(
        "func f(x: int):\n    match x:\n        Color.RED:\n            pass\n",
    );
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            if let MatchPattern::EnumVariant { enum_name, .. } = &s.arms[0].pattern {
                assert_eq!(enum_name.span.file, test_file());
            } else {
                panic!("expected EnumVariant");
            }
        }
        _ => panic!("expected Match"),
    }
}

// ── Match Rest pattern ────────────────────────────────────────────────────

#[test]
fn test_match_array_with_rest_pattern() {
    // [first, ..] — any array starting with one element
    let stmts = body(
        "func f(arr: Array):\n    match arr:\n        [first, ..]:\n            pass\n",
    );
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            if let MatchPattern::Array(pats) = &s.arms[0].pattern {
                assert_eq!(pats.len(), 2);
                assert!(matches!(pats[1], MatchPattern::Rest));
            } else {
                panic!("expected Array pattern");
            }
        }
        _ => panic!("expected Match"),
    }
}

#[test]
fn test_match_array_rest_only() {
    // [..] — matches any array regardless of length
    let stmts = body(
        "func f(arr: Array):\n    match arr:\n        [..]:\n            pass\n",
    );
    match &stmts[0].kind {
        StmtKind::Match(s) => {
            if let MatchPattern::Array(pats) = &s.arms[0].pattern {
                assert_eq!(pats.len(), 1);
                assert!(matches!(pats[0], MatchPattern::Rest));
            } else {
                panic!("expected Array pattern");
            }
        }
        _ => panic!("expected Match"),
    }
}

// ── ExprStmt ─────────────────────────────────────────────────────────────

#[test]
fn test_expr_stmt_call() {
    let stmts = body("func f():\n    print(\"hi\")\n");
    match &stmts[0].kind {
        StmtKind::ExprStmt(e) => {
            assert!(matches!(e.kind, ExprKind::Call { .. }));
        }
        _ => panic!("expected ExprStmt"),
    }
}
