use super::*;

fn first_expr(func_source: &str) -> ast::Expr {
    let f = first_func(func_source);
    match &f.body[0].kind {
        StmtKind::Return(Some(e)) => e.clone(),
        StmtKind::ExprStmt(e) => e.clone(),
        StmtKind::VarDecl(v) => v.initializer.clone().expect("no initializer"),
        StmtKind::Assign(a) => a.value.clone(),
        _ => panic!("unexpected stmt kind: {:?}", f.body[0].kind),
    }
}

// ── Literals ─────────────────────────────────────────────────────────────

#[test]
fn test_expr_int_lit() {
    let e = first_expr("func f() -> int:\n    return 42\n");
    assert!(matches!(e.kind, ExprKind::IntLit(42)));
}

#[test]
fn test_expr_int_lit_negative() {
    let e = first_expr("func f() -> int:\n    return -1\n");
    // could be IntLit(-1) or UnaryOp(Neg, IntLit(1))
    match &e.kind {
        ExprKind::IntLit(-1) => {}
        ExprKind::UnaryOp(UnaryOp::Neg, inner) => {
            assert!(matches!(inner.kind, ExprKind::IntLit(1)));
        }
        _ => panic!("unexpected expr: {:?}", e.kind),
    }
}

#[test]
fn test_expr_float_lit() {
    let e = first_expr("func f() -> float:\n    return 3.14\n");
    assert!(matches!(e.kind, ExprKind::FloatLit(v) if (v - 3.14).abs() < 1e-9));
}

#[test]
fn test_expr_string_lit() {
    let e = first_expr("func f() -> String:\n    return \"hello\"\n");
    assert!(matches!(e.kind, ExprKind::StringLit(ref s) if s == "hello"));
}

#[test]
fn test_expr_bool_lit_true() {
    let e = first_expr("func f() -> bool:\n    return true\n");
    assert!(matches!(e.kind, ExprKind::BoolLit(true)));
}

#[test]
fn test_expr_bool_lit_false() {
    let e = first_expr("func f() -> bool:\n    return false\n");
    assert!(matches!(e.kind, ExprKind::BoolLit(false)));
}

#[test]
fn test_expr_null() {
    let e = first_expr("func f():\n    return null\n");
    assert!(matches!(e.kind, ExprKind::Null));
}

// ── Names ────────────────────────────────────────────────────────────────

#[test]
fn test_expr_name() {
    let e = first_expr("func f(x: int) -> int:\n    return x\n");
    assert!(matches!(e.kind, ExprKind::Name(ref n) if n == "x"));
}

#[test]
fn test_expr_self() {
    let e = first_expr("func f():\n    return self\n");
    assert!(matches!(e.kind, ExprKind::SelfExpr));
}

#[test]
fn test_expr_super() {
    let e = first_expr("func f():\n    return super\n");
    assert!(matches!(e.kind, ExprKind::SuperExpr));
}

// ── Access ───────────────────────────────────────────────────────────────

#[test]
fn test_expr_attribute_access() {
    let e = first_expr("func f() -> int:\n    return self.hp\n");
    match &e.kind {
        ExprKind::Attribute(obj, attr) => {
            assert!(matches!(obj.kind, ExprKind::SelfExpr));
            assert_eq!(attr.value, "hp");
        }
        _ => panic!("expected Attribute"),
    }
}

#[test]
fn test_expr_subscript() {
    let e = first_expr("func f(arr: Array) -> int:\n    return arr[0]\n");
    match &e.kind {
        ExprKind::Subscript(obj, idx) => {
            assert!(matches!(obj.kind, ExprKind::Name(ref n) if n == "arr"));
            assert!(matches!(idx.kind, ExprKind::IntLit(0)));
        }
        _ => panic!("expected Subscript"),
    }
}

// ── Calls ────────────────────────────────────────────────────────────────

#[test]
fn test_expr_call_no_args() {
    let e = first_expr("func f():\n    foo()\n");
    match &e.kind {
        ExprKind::Call { callee, args, kwargs } => {
            assert!(matches!(callee.kind, ExprKind::Name(ref n) if n == "foo"));
            assert!(args.is_empty());
            assert!(kwargs.is_empty());
        }
        _ => panic!("expected Call"),
    }
}

#[test]
fn test_expr_call_with_args() {
    let e = first_expr("func f():\n    print(1, 2, 3)\n");
    match &e.kind {
        ExprKind::Call { args, .. } => assert_eq!(args.len(), 3),
        _ => panic!("expected Call"),
    }
}

#[test]
fn test_expr_call_method() {
    let e = first_expr("func f():\n    self.take_damage(10)\n");
    match &e.kind {
        ExprKind::Call { callee, args, .. } => {
            assert!(matches!(callee.kind, ExprKind::Attribute(_, _)));
            assert_eq!(args.len(), 1);
        }
        _ => panic!("expected Call"),
    }
}

#[test]
fn test_expr_call_with_kwargs() {
    // GDScript doesn't natively use kwargs in the same way, but the AST supports it
    // Test that a named argument parses into kwargs
    let e = first_expr("func f():\n    foo(key = 1)\n");
    match &e.kind {
        ExprKind::Call { kwargs, .. } => assert_eq!(kwargs.len(), 1),
        _ => panic!("expected Call"),
    }
}

// ── Binary operators ─────────────────────────────────────────────────────

#[test]
fn test_expr_binop_add() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a + b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Add, _)));
}

#[test]
fn test_expr_binop_sub() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a - b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Sub, _)));
}

#[test]
fn test_expr_binop_mul() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a * b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Mul, _)));
}

#[test]
fn test_expr_binop_div() {
    let e = first_expr("func f(a: int, b: int) -> float:\n    return a / b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Div, _)));
}

#[test]
fn test_expr_binop_mod() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a % b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Mod, _)));
}

#[test]
fn test_expr_binop_pow() {
    let e = first_expr("func f(a: float, b: float) -> float:\n    return a ** b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Pow, _)));
}

#[test]
fn test_expr_binop_eq() {
    let e = first_expr("func f(a: int, b: int) -> bool:\n    return a == b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Eq, _)));
}

#[test]
fn test_expr_binop_ne() {
    let e = first_expr("func f(a: int, b: int) -> bool:\n    return a != b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Ne, _)));
}

#[test]
fn test_expr_binop_lt() {
    let e = first_expr("func f(a: int, b: int) -> bool:\n    return a < b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Lt, _)));
}

#[test]
fn test_expr_binop_gt() {
    let e = first_expr("func f(a: int, b: int) -> bool:\n    return a > b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Gt, _)));
}

#[test]
fn test_expr_binop_le() {
    let e = first_expr("func f(a: int, b: int) -> bool:\n    return a <= b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Le, _)));
}

#[test]
fn test_expr_binop_ge() {
    let e = first_expr("func f(a: int, b: int) -> bool:\n    return a >= b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Ge, _)));
}

#[test]
fn test_expr_binop_and() {
    let e = first_expr("func f(a: bool, b: bool) -> bool:\n    return a and b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::And, _)));
}

#[test]
fn test_expr_binop_or() {
    let e = first_expr("func f(a: bool, b: bool) -> bool:\n    return a or b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Or, _)));
}

#[test]
fn test_expr_or_backslash_continuation() {
    // `a or \<newline> b` — backslash continuation should be transparent in or-expressions
    let e = first_expr("func f(a: bool, b: bool) -> bool:\n    return a or \\\n        b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Or, _)));
}

#[test]
fn test_expr_and_backslash_continuation() {
    // `a and \<newline> b` — backslash continuation should be transparent in and-expressions
    let e = first_expr("func f(a: bool, b: bool) -> bool:\n    return a and \\\n        b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::And, _)));
}

#[test]
fn test_expr_binop_bitand() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a & b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::BitAnd, _)));
}

#[test]
fn test_expr_binop_bitor() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a | b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::BitOr, _)));
}

#[test]
fn test_expr_binop_bitxor() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a ^ b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::BitXor, _)));
}

#[test]
fn test_expr_binop_shl() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a << b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Shl, _)));
}

#[test]
fn test_expr_binop_shr() {
    let e = first_expr("func f(a: int, b: int) -> int:\n    return a >> b\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Shr, _)));
}

#[test]
fn test_expr_binop_is() {
    let e = first_expr("func f(n: Node) -> bool:\n    return n is Node2D\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Is, _)));
}

#[test]
fn test_expr_binop_is_not() {
    let e = first_expr("func f(n: Node) -> bool:\n    return n is not Node2D\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::IsNot, _)));
}

#[test]
fn test_expr_binop_in() {
    let e = first_expr("func f(x: int, arr: Array) -> bool:\n    return x in arr\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::In, _)));
}

#[test]
fn test_expr_binop_not_in() {
    let e = first_expr("func f(x: int, arr: Array) -> bool:\n    return x not in arr\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::NotIn, _)));
}

#[test]
fn test_expr_binop_as() {
    let e = first_expr("func f(n: Node):\n    return n as Node2D\n");
    assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::As, _)));
}

// ── Unary operators ──────────────────────────────────────────────────────

#[test]
fn test_expr_unary_neg() {
    let e = first_expr("func f(x: int) -> int:\n    return -x\n");
    assert!(matches!(e.kind, ExprKind::UnaryOp(UnaryOp::Neg, _)));
}

#[test]
fn test_expr_unary_not() {
    let e = first_expr("func f(x: bool) -> bool:\n    return not x\n");
    assert!(matches!(e.kind, ExprKind::UnaryOp(UnaryOp::Not, _)));
}

#[test]
fn test_expr_unary_bitnot() {
    let e = first_expr("func f(x: int) -> int:\n    return ~x\n");
    assert!(matches!(e.kind, ExprKind::UnaryOp(UnaryOp::BitNot, _)));
}

// ── Await ────────────────────────────────────────────────────────────────

#[test]
fn test_expr_await() {
    let f = first_func("func fetch():\n    var result := await get_tree().process_frame\n");
    let stmts = &f.body;
    match &stmts[0].kind {
        StmtKind::VarDecl(v) => {
            let init = v.initializer.as_ref().unwrap();
            assert!(matches!(init.kind, ExprKind::Await(_)));
        }
        _ => panic!("expected VarDecl"),
    }
}

#[test]
fn test_expr_await_sets_is_coroutine() {
    let f = first_func("func fetch():\n    await some_signal\n");
    assert!(f.is_coroutine);
}

// ── Ternary ──────────────────────────────────────────────────────────────

#[test]
fn test_expr_ternary() {
    let e = first_expr("func f(x: bool) -> int:\n    return 1 if x else 0\n");
    assert!(matches!(e.kind, ExprKind::Ternary { .. }));
}

#[test]
fn test_expr_ternary_branches() {
    let e = first_expr("func f(x: bool) -> int:\n    return 10 if x else 20\n");
    match &e.kind {
        ExprKind::Ternary { then_expr, else_expr, .. } => {
            assert!(matches!(then_expr.kind, ExprKind::IntLit(10)));
            assert!(matches!(else_expr.kind, ExprKind::IntLit(20)));
        }
        _ => panic!("expected Ternary"),
    }
}

// ── Lambda ───────────────────────────────────────────────────────────────

#[test]
fn test_expr_lambda_no_params() {
    let e = first_expr("func f():\n    var fn := func(): 42\n");
    assert!(matches!(e.kind, ExprKind::Lambda { .. }));
}

#[test]
fn test_expr_lambda_with_params() {
    let e = first_expr("func f():\n    var fn := func(x: int): x * 2\n");
    match &e.kind {
        ExprKind::Lambda { params, .. } => assert_eq!(params.len(), 1),
        _ => panic!("expected Lambda"),
    }
}

#[test]
fn test_expr_lambda_is_coroutine_false_without_await() {
    let e = first_expr("func f():\n    var fn := func(): 42\n");
    match &e.kind {
        ExprKind::Lambda { is_coroutine, .. } => assert!(!is_coroutine),
        _ => panic!("expected Lambda"),
    }
}

#[test]
fn test_expr_lambda_is_coroutine_true_with_await_in_body() {
    // await inside the lambda — lambda.is_coroutine must be true
    let e = first_expr(
        "func outer():\n    var fn := func():\n        await some_signal\n",
    );
    match &e.kind {
        ExprKind::Lambda { is_coroutine, .. } => {
            assert!(*is_coroutine, "lambda should be marked coroutine");
        }
        _ => panic!("expected Lambda"),
    }
}

#[test]
fn test_expr_lambda_block_body_multi_stmt() {
    // func(x): \n    var y := x * 2\n    return y
    // body is Vec<Stmt> with 2 elements
    let e = first_expr(
        "func f():\n    var fn := func(x: int):\n        var y := x * 2\n        return y\n",
    );
    match &e.kind {
        ExprKind::Lambda { body, .. } => {
            assert_eq!(body.len(), 2, "lambda body should have 2 statements");
            assert!(matches!(body[0].kind, StmtKind::VarDecl(_)));
            assert!(matches!(body[1].kind, StmtKind::Return(_)));
        }
        _ => panic!("expected Lambda"),
    }
}

// ── Array and Dict literals ───────────────────────────────────────────────

#[test]
fn test_expr_array_literal_empty() {
    let e = first_expr("func f() -> Array:\n    return []\n");
    assert!(matches!(e.kind, ExprKind::Array(ref elems) if elems.is_empty()));
}

#[test]
fn test_expr_array_literal_elements() {
    let e = first_expr("func f() -> Array:\n    return [1, 2, 3]\n");
    assert!(matches!(e.kind, ExprKind::Array(ref elems) if elems.len() == 3));
}

#[test]
fn test_expr_dict_literal_empty() {
    let e = first_expr("func f() -> Dictionary:\n    return {}\n");
    assert!(matches!(e.kind, ExprKind::Dict(ref pairs) if pairs.is_empty()));
}

#[test]
fn test_expr_dict_literal_pairs() {
    let e = first_expr("func f() -> Dictionary:\n    return {\"a\": 1, \"b\": 2}\n");
    assert!(matches!(e.kind, ExprKind::Dict(ref pairs) if pairs.len() == 2));
}

// ── Node shorthands ──────────────────────────────────────────────────────

#[test]
fn test_expr_get_node() {
    let e = first_expr("func f():\n    var n := $Player\n");
    assert!(matches!(e.kind, ExprKind::GetNode(ref s) if s.value == "Player"));
}

#[test]
fn test_expr_get_node_path() {
    let e = first_expr("func f():\n    var n := $UI/HealthBar\n");
    assert!(matches!(e.kind, ExprKind::GetNode(ref s) if s.value == "UI/HealthBar"));
}

#[test]
fn test_expr_unique_node() {
    let e = first_expr("func f():\n    var n := %HealthBar\n");
    assert!(matches!(e.kind, ExprKind::UniqueNode(ref s) if s.value == "HealthBar"));
}

// ── Inferred type is None after parsing ──────────────────────────────────

#[test]
fn test_expr_inferred_type_none_after_parse_int_lit() {
    let e = first_expr("func f() -> int:\n    return 1\n");
    assert!(e.inferred_type.is_none());
}

#[test]
fn test_expr_inferred_type_none_after_parse_call() {
    let e = first_expr("func f():\n    foo()\n");
    assert!(e.inferred_type.is_none());
}

// ── Operator precedence ──────────────────────────────────────────────────

#[test]
fn test_precedence_mul_before_add() {
    // a + b * c  should parse as  a + (b * c)
    let e = first_expr("func f(a: int, b: int, c: int) -> int:\n    return a + b * c\n");
    match &e.kind {
        ExprKind::BinOp(_, BinOp::Add, rhs) => {
            assert!(matches!(rhs.kind, ExprKind::BinOp(_, BinOp::Mul, _)));
        }
        _ => panic!("expected Add at top level, got {:?}", e.kind),
    }
}

#[test]
fn test_precedence_parens_override() {
    // (a + b) * c  should parse as  (a + b) * c
    let e = first_expr("func f(a: int, b: int, c: int) -> int:\n    return (a + b) * c\n");
    match &e.kind {
        ExprKind::BinOp(lhs, BinOp::Mul, _) => {
            assert!(matches!(lhs.kind, ExprKind::BinOp(_, BinOp::Add, _)));
        }
        _ => panic!("expected Mul at top level, got {:?}", e.kind),
    }
}

#[test]
fn test_precedence_pow_is_left_associative() {
    // Per spec: ** is left-associative, so 2 ** 2 ** 3 == (2 ** 2) ** 3
    // The top-level node is Pow and its LHS is also Pow.
    let e = first_expr("func f() -> int:\n    return 2 ** 2 ** 3\n");
    match &e.kind {
        ExprKind::BinOp(lhs, BinOp::Pow, _) => {
            assert!(
                matches!(lhs.kind, ExprKind::BinOp(_, BinOp::Pow, _)),
                "LHS of ** should itself be **, got {:?}",
                lhs.kind,
            );
        }
        _ => panic!("expected Pow at top level, got {:?}", e.kind),
    }
}

#[test]
fn test_precedence_unary_neg_applied_after_pow() {
    // Per spec: ** has higher precedence than unary -/+/~
    // so -a ** 2 parses as -(a ** 2), not (-a) ** 2
    let e = first_expr("func f(a: float) -> float:\n    return -a ** 2\n");
    match &e.kind {
        ExprKind::UnaryOp(UnaryOp::Neg, inner) => {
            assert!(
                matches!(inner.kind, ExprKind::BinOp(_, BinOp::Pow, _)),
                "inner of unary neg should be Pow, got {:?}",
                inner.kind,
            );
        }
        _ => panic!("expected UnaryOp(Neg) at top level, got {:?}", e.kind),
    }
}
