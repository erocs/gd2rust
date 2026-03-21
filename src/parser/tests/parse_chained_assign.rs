use super::*;

// ── parse_chained_assign.rs — Phase 8 ────────────────────────────────────────
//
// Tests that `a = b = value` parses into
// `StmtKind::ChainedAssign { targets: Vec<Expr>, value: Expr }`.
//
// New AST node required (not yet implemented — tests fail to compile first):
//   StmtKind::ChainedAssign { targets: Vec<Expr>, value: Expr }
// ─────────────────────────────────────────────────────────────────────────────

fn body(source: &str) -> Vec<ast::Stmt> {
    first_func(source).body
}

// ── basic two-target chain ────────────────────────────────────────────────────

#[test]
fn test_chained_assign_two_targets_is_chained_kind() {
    // `a = b = 5` must produce StmtKind::ChainedAssign, not plain Assign
    let stmts = body("func f():\n    var a = 0\n    var b = 0\n    a = b = 5\n");
    // stmts[2] is the chained assignment
    assert!(
        matches!(stmts[2].kind, StmtKind::ChainedAssign { .. }),
        "expected StmtKind::ChainedAssign, got {:?}", stmts[2].kind
    );
}

#[test]
fn test_chained_assign_two_targets_has_two_targets() {
    let stmts = body("func f():\n    var a = 0\n    var b = 0\n    a = b = 5\n");
    match &stmts[2].kind {
        StmtKind::ChainedAssign { targets, .. } => {
            assert_eq!(targets.len(), 2, "expected 2 targets, got {}", targets.len());
        }
        k => panic!("expected ChainedAssign, got {:?}", k),
    }
}

#[test]
fn test_chained_assign_value_is_int_lit() {
    let stmts = body("func f():\n    var a = 0\n    var b = 0\n    a = b = 42\n");
    match &stmts[2].kind {
        StmtKind::ChainedAssign { value, .. } => {
            assert!(
                matches!(value.kind, ExprKind::IntLit(42)),
                "expected IntLit(42) as value, got {:?}", value.kind
            );
        }
        k => panic!("expected ChainedAssign, got {:?}", k),
    }
}

// ── target identity ───────────────────────────────────────────────────────────

#[test]
fn test_chained_assign_targets_are_names() {
    let stmts = body("func f():\n    var x = 0\n    var y = 0\n    x = y = 0\n");
    match &stmts[2].kind {
        StmtKind::ChainedAssign { targets, .. } => {
            for t in targets {
                assert!(
                    matches!(t.kind, ExprKind::Name(_)),
                    "expected Name target, got {:?}", t.kind
                );
            }
        }
        k => panic!("expected ChainedAssign, got {:?}", k),
    }
}

// ── plain assignment is not chained ──────────────────────────────────────────

#[test]
fn test_plain_assign_is_not_chained_kind() {
    // `a = 5` must remain StmtKind::Assign, not ChainedAssign
    let stmts = body("func f():\n    var a = 0\n    a = 5\n");
    assert!(
        matches!(stmts[1].kind, StmtKind::Assign(_)),
        "expected plain Assign for `a = 5`, got {:?}", stmts[1].kind
    );
}
