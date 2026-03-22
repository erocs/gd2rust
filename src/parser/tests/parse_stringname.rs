use super::*;

// ── StringName literals: &"name" → ExprKind::StringNameLit ───────────────────

fn first_return_expr(source: &str) -> ExprKind {
    let file = parse_str(source);
    let func = file.items[0].as_func().expect("expected func");
    let stmt = &func.body[0];
    if let StmtKind::Return(Some(e)) = &stmt.kind {
        e.kind.clone()
    } else {
        panic!("expected Return with expr, got: {:?}", stmt.kind)
    }
}

#[test]
fn test_stringname_literal_parses_to_stringname_lit_kind() {
    let kind = first_return_expr(
        "extends Node\nfunc f() -> StringName:\n    return &\"my_signal\"\n"
    );
    assert!(
        matches!(kind, ExprKind::StringNameLit(_)),
        "expected StringNameLit, got: {kind:?}"
    );
}

#[test]
fn test_stringname_literal_value_is_inner_string() {
    let kind = first_return_expr(
        "extends Node\nfunc f() -> StringName:\n    return &\"connect\"\n"
    );
    if let ExprKind::StringNameLit(s) = kind {
        assert_eq!(s, "connect");
    } else {
        panic!("expected StringNameLit, got: {kind:?}");
    }
}

#[test]
fn test_amp_before_non_string_is_not_stringname() {
    // x & y should still parse as BitAnd, not StringNameLit
    let file = parse_str(
        "extends Node\nfunc f() -> int:\n    return x & y\n"
    );
    let func = file.items[0].as_func().unwrap();
    let stmt = &func.body[0];
    if let StmtKind::Return(Some(e)) = &stmt.kind {
        assert!(
            matches!(e.kind, ExprKind::BinOp(_, BinOp::BitAnd, _)),
            "expected BitAnd, got: {:?}", e.kind
        );
    } else {
        panic!("expected Return with expr");
    }
}

#[test]
fn test_stringname_as_function_argument() {
    // connect(&"signal_name", ...) should parse without error
    let file = parse_str(
        "extends Node\nfunc f() -> void:\n    connect(&\"pressed\", Callable())\n"
    );
    let func = file.items[0].as_func().unwrap();
    assert!(!func.body.is_empty(), "expected non-empty body");
}

#[test]
fn test_stringname_as_var_default() {
    // var x = &"node_name" should parse the default as StringNameLit
    let cv = first_class_var("extends Node\nvar x = &\"node_name\"\n");
    let dv = cv.default_value.expect("expected default value");
    assert!(
        matches!(dv.kind, ExprKind::StringNameLit(_)),
        "expected StringNameLit for default, got: {:?}", dv.kind
    );
}
