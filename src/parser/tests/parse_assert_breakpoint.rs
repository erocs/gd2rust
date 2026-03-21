use super::*;

// ── parse_assert_breakpoint.rs — Phase 6 ─────────────────────────────────────
//
// Tests that `assert(cond)`, `assert(cond, msg)`, and `breakpoint` are each
// parsed into the correct AST statement kind.
//
// New AST nodes required (not yet implemented — tests fail to compile first):
//   StmtKind::Assert { condition: Expr, message: Option<Expr> }
//   StmtKind::Breakpoint
//
// New lexer token required:
//   Token::Breakpoint  (keyword "breakpoint")
// ─────────────────────────────────────────────────────────────────────────────

fn body(source: &str) -> Vec<ast::Stmt> {
    first_func(source).body
}

// ── assert(cond) ─────────────────────────────────────────────────────────────

#[test]
fn test_assert_no_message_is_assert_kind() {
    // `assert(x > 0)` must produce StmtKind::Assert, not ExprStmt(Call)
    let stmts = body("func f(x: int):\n    assert(x > 0)\n");
    assert!(
        matches!(stmts[0].kind, StmtKind::Assert { .. }),
        "expected StmtKind::Assert, got {:?}", stmts[0].kind
    );
}

#[test]
fn test_assert_no_message_has_none_message() {
    let stmts = body("func f(x: int):\n    assert(x > 0)\n");
    match &stmts[0].kind {
        StmtKind::Assert { message, .. } => {
            assert!(message.is_none(), "expected no message, got {:?}", message);
        }
        k => panic!("expected Assert, got {:?}", k),
    }
}

#[test]
fn test_assert_no_message_condition_is_binop() {
    let stmts = body("func f(x: int):\n    assert(x > 0)\n");
    match &stmts[0].kind {
        StmtKind::Assert { condition, .. } => {
            assert!(
                matches!(condition.kind, ExprKind::BinOp(_, BinOp::Gt, _)),
                "expected BinOp::Gt condition, got {:?}", condition.kind
            );
        }
        k => panic!("expected Assert, got {:?}", k),
    }
}

// ── assert(cond, msg) ────────────────────────────────────────────────────────

#[test]
fn test_assert_with_message_is_assert_kind() {
    let stmts = body("func f(ok: bool):\n    assert(ok, \"must be ok\")\n");
    assert!(
        matches!(stmts[0].kind, StmtKind::Assert { .. }),
        "expected StmtKind::Assert, got {:?}", stmts[0].kind
    );
}

#[test]
fn test_assert_with_message_has_some_message() {
    let stmts = body("func f(ok: bool):\n    assert(ok, \"must be ok\")\n");
    match &stmts[0].kind {
        StmtKind::Assert { message, .. } => {
            assert!(message.is_some(), "expected Some message");
        }
        k => panic!("expected Assert, got {:?}", k),
    }
}

#[test]
fn test_assert_with_message_message_is_string_lit() {
    let stmts = body("func f(ok: bool):\n    assert(ok, \"fail\")\n");
    match &stmts[0].kind {
        StmtKind::Assert { message: Some(msg), .. } => {
            assert!(
                matches!(msg.kind, ExprKind::StringLit(ref s) if s == "fail"),
                "expected StringLit(\"fail\"), got {:?}", msg.kind
            );
        }
        k => panic!("expected Assert with message, got {:?}", k),
    }
}

// ── breakpoint ───────────────────────────────────────────────────────────────

#[test]
fn test_breakpoint_is_breakpoint_kind() {
    let stmts = body("func f():\n    breakpoint\n");
    assert!(
        matches!(stmts[0].kind, StmtKind::Breakpoint),
        "expected StmtKind::Breakpoint, got {:?}", stmts[0].kind
    );
}

#[test]
fn test_breakpoint_in_nested_body() {
    // breakpoint inside an if body must still parse correctly
    let stmts = body("func f(debug: bool):\n    if debug:\n        breakpoint\n");
    match &stmts[0].kind {
        StmtKind::If(s) => {
            assert!(
                matches!(s.then_body[0].kind, StmtKind::Breakpoint),
                "expected Breakpoint in then_body, got {:?}", s.then_body[0].kind
            );
        }
        k => panic!("expected If, got {:?}", k),
    }
}

// ── mixed in one method body ─────────────────────────────────────────────────

#[test]
fn test_assert_and_breakpoint_in_same_body() {
    // Both nodes may appear in the same method body without error.
    let stmts = body("func f(x: int):\n    assert(x >= 0)\n    breakpoint\n    return\n");
    assert_eq!(stmts.len(), 3, "expected 3 statements");
    assert!(matches!(stmts[0].kind, StmtKind::Assert { .. }));
    assert!(matches!(stmts[1].kind, StmtKind::Breakpoint));
    assert!(matches!(stmts[2].kind, StmtKind::Return(None)));
}
