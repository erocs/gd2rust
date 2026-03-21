use super::*;

// ── parse_slice.rs — Phase 8 ──────────────────────────────────────────────────
//
// Tests that array slice syntax `arr[a:b]`, `arr[:b]`, `arr[a:]` each parse
// into `ExprKind::Slice { object, start, stop }`.
//
// New AST node required (not yet implemented — tests fail to compile first):
//   ExprKind::Slice { object: Box<Expr>, start: Option<Box<Expr>>, stop: Option<Box<Expr>> }
// ─────────────────────────────────────────────────────────────────────────────

fn first_stmt_expr(source: &str) -> ast::Expr {
    let body = first_func(source).body;
    match &body[0].kind {
        StmtKind::ExprStmt(e) => e.clone(),
        k => panic!("expected ExprStmt, got {:?}", k),
    }
}

fn first_assign_value(source: &str) -> ast::Expr {
    let body = first_func(source).body;
    match &body[0].kind {
        StmtKind::Assign(a) => a.value.clone(),
        k => panic!("expected Assign, got {:?}", k),
    }
}

// ── arr[a:b] — both bounds ────────────────────────────────────────────────────

#[test]
fn test_slice_both_bounds_is_slice_kind() {
    // `var s = arr[1:3]` must produce ExprKind::Slice, not Subscript
    let src = "func f(arr: Array):\n    var s = arr[1:3]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().expect("expected initializer");
            assert!(
                matches!(init.kind, ExprKind::Slice { .. }),
                "expected ExprKind::Slice, got {:?}", init.kind
            );
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

#[test]
fn test_slice_both_bounds_start_is_some() {
    let src = "func f(arr: Array):\n    var s = arr[1:3]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            match &init.kind {
                ExprKind::Slice { start, .. } => {
                    assert!(start.is_some(), "expected Some(start)");
                }
                k => panic!("expected Slice, got {:?}", k),
            }
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

#[test]
fn test_slice_both_bounds_stop_is_some() {
    let src = "func f(arr: Array):\n    var s = arr[1:3]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            match &init.kind {
                ExprKind::Slice { stop, .. } => {
                    assert!(stop.is_some(), "expected Some(stop)");
                }
                k => panic!("expected Slice, got {:?}", k),
            }
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

// ── arr[:b] — no start ────────────────────────────────────────────────────────

#[test]
fn test_slice_no_start_is_slice_kind() {
    let src = "func f(arr: Array):\n    var s = arr[:5]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            assert!(
                matches!(init.kind, ExprKind::Slice { .. }),
                "expected ExprKind::Slice, got {:?}", init.kind
            );
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

#[test]
fn test_slice_no_start_start_is_none() {
    let src = "func f(arr: Array):\n    var s = arr[:5]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            match &init.kind {
                ExprKind::Slice { start, stop, .. } => {
                    assert!(start.is_none(), "expected None start for arr[:5]");
                    assert!(stop.is_some(), "expected Some(stop) for arr[:5]");
                }
                k => panic!("expected Slice, got {:?}", k),
            }
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

// ── arr[a:] — no stop ─────────────────────────────────────────────────────────

#[test]
fn test_slice_no_stop_is_slice_kind() {
    let src = "func f(arr: Array):\n    var s = arr[2:]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            assert!(
                matches!(init.kind, ExprKind::Slice { .. }),
                "expected ExprKind::Slice, got {:?}", init.kind
            );
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

#[test]
fn test_slice_no_stop_stop_is_none() {
    let src = "func f(arr: Array):\n    var s = arr[2:]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            match &init.kind {
                ExprKind::Slice { start, stop, .. } => {
                    assert!(start.is_some(), "expected Some(start) for arr[2:]");
                    assert!(stop.is_none(), "expected None stop for arr[2:]");
                }
                k => panic!("expected Slice, got {:?}", k),
            }
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

// ── slice object ──────────────────────────────────────────────────────────────

#[test]
fn test_slice_object_is_name_expr() {
    // The `object` in `arr[1:3]` must be the Name("arr") expression.
    let src = "func f(arr: Array):\n    var s = arr[1:3]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            match &init.kind {
                ExprKind::Slice { object, .. } => {
                    assert!(
                        matches!(object.kind, ExprKind::Name(ref n) if n == "arr"),
                        "expected Name(\"arr\") as slice object, got {:?}", object.kind
                    );
                }
                k => panic!("expected Slice, got {:?}", k),
            }
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}

// ── plain subscript still works ───────────────────────────────────────────────

#[test]
fn test_regular_subscript_not_slice() {
    // `arr[0]` must remain Subscript, not Slice.
    let src = "func f(arr: Array):\n    var x = arr[0]\n";
    let body = first_func(src).body;
    match &body[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            assert!(
                matches!(init.kind, ExprKind::Subscript(_, _)),
                "expected Subscript (not Slice) for arr[0], got {:?}", init.kind
            );
        }
        k => panic!("expected VarDecl, got {:?}", k),
    }
}
