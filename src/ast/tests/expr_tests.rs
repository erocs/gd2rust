use super::*;

fn expr(kind: ExprKind) -> Expr {
    Expr { span: sp(), inferred_type: None, kind }
}

// Literals
#[test]
fn test_expr_int_lit_positive() {
    let e = expr(ExprKind::IntLit(42));
    assert!(matches!(e.kind, ExprKind::IntLit(42)));
    assert!(e.inferred_type.is_none());
}

#[test]
fn test_expr_int_lit_negative() {
    let e = expr(ExprKind::IntLit(-7));
    assert!(matches!(e.kind, ExprKind::IntLit(-7)));
}

#[test]
fn test_expr_int_lit_zero() {
    let e = expr(ExprKind::IntLit(0));
    assert!(matches!(e.kind, ExprKind::IntLit(0)));
}

#[test]
fn test_expr_float_lit() {
    let e = expr(ExprKind::FloatLit(3.14));
    if let ExprKind::FloatLit(v) = e.kind {
        assert!((v - 3.14).abs() < 1e-9);
    } else {
        panic!("expected FloatLit");
    }
}

#[test]
fn test_expr_string_lit() {
    let e = expr(ExprKind::StringLit("hello world".to_string()));
    if let ExprKind::StringLit(s) = &e.kind {
        assert_eq!(s, "hello world");
    }
}

#[test]
fn test_expr_string_lit_empty() {
    let e = expr(ExprKind::StringLit(String::new()));
    if let ExprKind::StringLit(s) = &e.kind {
        assert!(s.is_empty());
    }
}

#[test]
fn test_expr_bool_lit_true() {
    let e = expr(ExprKind::BoolLit(true));
    assert!(matches!(e.kind, ExprKind::BoolLit(true)));
}

#[test]
fn test_expr_bool_lit_false() {
    let e = expr(ExprKind::BoolLit(false));
    assert!(matches!(e.kind, ExprKind::BoolLit(false)));
}

#[test]
fn test_expr_null() {
    let e = expr(ExprKind::Null);
    assert!(matches!(e.kind, ExprKind::Null));
}

// Names
#[test]
fn test_expr_name() {
    let e = expr(ExprKind::Name("my_var".to_string()));
    if let ExprKind::Name(n) = &e.kind {
        assert_eq!(n, "my_var");
    }
}

#[test]
fn test_expr_self_expr() {
    let e = expr(ExprKind::SelfExpr);
    assert!(matches!(e.kind, ExprKind::SelfExpr));
}

#[test]
fn test_expr_super_expr() {
    let e = expr(ExprKind::SuperExpr);
    assert!(matches!(e.kind, ExprKind::SuperExpr));
}

// Access
#[test]
fn test_expr_attribute() {
    let e = expr(ExprKind::Attribute(
        Box::new(expr(ExprKind::SelfExpr)),
        spd("health".to_string()),
    ));
    if let ExprKind::Attribute(obj, attr) = &e.kind {
        assert!(matches!(obj.kind, ExprKind::SelfExpr));
        assert_eq!(attr.value, "health");
    }
}

#[test]
fn test_expr_subscript() {
    let e = expr(ExprKind::Subscript(
        Box::new(name_expr("items")),
        Box::new(int_expr(0)),
    ));
    if let ExprKind::Subscript(arr, idx) = &e.kind {
        assert!(matches!(arr.kind, ExprKind::Name(_)));
        assert!(matches!(idx.kind, ExprKind::IntLit(0)));
    }
}

// Call
#[test]
fn test_expr_call_no_args_no_kwargs() {
    let e = expr(ExprKind::Call {
        callee: Box::new(name_expr("do_something")),
        args: vec![],
        kwargs: vec![],
    });
    if let ExprKind::Call { args, kwargs, .. } = &e.kind {
        assert!(args.is_empty());
        assert!(kwargs.is_empty());
    }
}

#[test]
fn test_expr_call_with_positional_args() {
    let e = expr(ExprKind::Call {
        callee: Box::new(name_expr("print")),
        args: vec![
            expr(ExprKind::StringLit("hello".to_string())),
            int_expr(42),
        ],
        kwargs: vec![],
    });
    if let ExprKind::Call { args, .. } = &e.kind {
        assert_eq!(args.len(), 2);
    }
}

#[test]
fn test_expr_call_with_kwargs() {
    let e = expr(ExprKind::Call {
        callee: Box::new(name_expr("create")),
        args: vec![],
        kwargs: vec![("from".to_string(), int_expr(0))],
    });
    if let ExprKind::Call { kwargs, .. } = &e.kind {
        assert_eq!(kwargs.len(), 1);
        assert_eq!(kwargs[0].0, "from");
    }
}

#[test]
fn test_expr_call_method_on_object() {
    // node.get_child(0)
    let receiver = expr(ExprKind::Attribute(
        Box::new(name_expr("node")),
        spd("get_child".to_string()),
    ));
    let e = expr(ExprKind::Call {
        callee: Box::new(receiver),
        args: vec![int_expr(0)],
        kwargs: vec![],
    });
    assert!(matches!(e.kind, ExprKind::Call { .. }));
}

// Operators
#[test]
fn test_expr_bin_op_add() {
    let e = expr(ExprKind::BinOp(
        Box::new(name_expr("a")),
        BinOp::Add,
        Box::new(int_expr(1)),
    ));
    if let ExprKind::BinOp(_, op, _) = &e.kind {
        assert_eq!(*op, BinOp::Add);
    }
}

#[test]
fn test_expr_bin_op_comparison() {
    let e = expr(ExprKind::BinOp(
        Box::new(name_expr("hp")),
        BinOp::Le,
        Box::new(int_expr(0)),
    ));
    if let ExprKind::BinOp(_, op, _) = &e.kind {
        assert_eq!(*op, BinOp::Le);
    }
}

#[test]
fn test_expr_unary_neg() {
    let e = expr(ExprKind::UnaryOp(UnaryOp::Neg, Box::new(int_expr(5))));
    if let ExprKind::UnaryOp(op, inner) = &e.kind {
        assert_eq!(*op, UnaryOp::Neg);
        assert!(matches!(inner.kind, ExprKind::IntLit(5)));
    }
}

#[test]
fn test_expr_unary_not() {
    let e = expr(ExprKind::UnaryOp(UnaryOp::Not, Box::new(bool_expr(true))));
    if let ExprKind::UnaryOp(op, _) = &e.kind {
        assert_eq!(*op, UnaryOp::Not);
    }
}

#[test]
fn test_expr_unary_bit_not() {
    let e = expr(ExprKind::UnaryOp(UnaryOp::BitNot, Box::new(int_expr(0xFF))));
    if let ExprKind::UnaryOp(op, _) = &e.kind {
        assert_eq!(*op, UnaryOp::BitNot);
    }
}

// GDScript-specific
#[test]
fn test_expr_await() {
    let e = expr(ExprKind::Await(Box::new(name_expr("signal_fired"))));
    if let ExprKind::Await(inner) = &e.kind {
        assert!(matches!(inner.kind, ExprKind::Name(_)));
    }
}

#[test]
fn test_expr_ternary_fields() {
    let e = expr(ExprKind::Ternary {
        condition: Box::new(bool_expr(true)),
        then_expr: Box::new(int_expr(1)),
        else_expr: Box::new(int_expr(0)),
    });
    if let ExprKind::Ternary { condition, then_expr, else_expr } = &e.kind {
        assert!(matches!(condition.kind, ExprKind::BoolLit(true)));
        assert!(matches!(then_expr.kind, ExprKind::IntLit(1)));
        assert!(matches!(else_expr.kind, ExprKind::IntLit(0)));
    } else {
        panic!("expected Ternary");
    }
}

#[test]
fn test_expr_lambda_no_params() {
    let ret = Stmt { span: sp(), kind: StmtKind::Return(Some(int_expr(42))) };
    let e = expr(ExprKind::Lambda {
        params: vec![],
        body: vec![ret],
        is_coroutine: false,
    });
    if let ExprKind::Lambda { params, body, is_coroutine } = &e.kind {
        assert!(params.is_empty());
        assert_eq!(body.len(), 1);
        assert!(matches!(body[0].kind, StmtKind::Return(Some(_))));
        assert!(!is_coroutine);
    }
}

#[test]
fn test_expr_lambda_with_params() {
    let param = Param {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        inferred_type: None,
    };
    let ret = Stmt { span: sp(), kind: StmtKind::Return(Some(name_expr("x"))) };
    let e = expr(ExprKind::Lambda {
        params: vec![param],
        body: vec![ret],
        is_coroutine: false,
    });
    if let ExprKind::Lambda { params, .. } = &e.kind {
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].name.value, "x");
    }
}

#[test]
fn test_lambda_with_await_body() {
    // lambda whose body contains an Await — is_coroutine must be true
    let await_expr = Expr {
        span: sp(),
        inferred_type: None,
        kind: ExprKind::Await(Box::new(name_expr("signal_timeout"))),
    };
    let await_stmt = Stmt { span: sp(), kind: StmtKind::ExprStmt(await_expr) };
    let e = expr(ExprKind::Lambda {
        params: vec![],
        body: vec![await_stmt],
        is_coroutine: true,
    });
    if let ExprKind::Lambda { body, is_coroutine, .. } = &e.kind {
        assert_eq!(body.len(), 1);
        assert!(matches!(body[0].kind, StmtKind::ExprStmt(_)));
        assert!(*is_coroutine);
    } else {
        panic!("expected Lambda");
    }
}

#[test]
fn test_lambda_body_is_vec_stmt_supports_var_decl() {
    // lambda with multi-statement body: var y = x * 2; return y
    let var_stmt = Stmt {
        span: sp(),
        kind: StmtKind::VarDecl(VarDecl {
            name: spd("y".to_string()),
            type_hint: None,
            initializer: Some(Expr {
                span: sp(),
                inferred_type: None,
                kind: ExprKind::BinOp(
                    Box::new(name_expr("x")),
                    BinOp::Mul,
                    Box::new(int_expr(2)),
                ),
            }),
            is_inferred: false,
            inferred_type: None,
        }),
    };
    let ret_stmt = Stmt { span: sp(), kind: StmtKind::Return(Some(name_expr("y"))) };
    let e = expr(ExprKind::Lambda {
        params: vec![],
        body: vec![var_stmt, ret_stmt],
        is_coroutine: false,
    });
    if let ExprKind::Lambda { body, .. } = &e.kind {
        assert_eq!(body.len(), 2);
        assert!(matches!(body[0].kind, StmtKind::VarDecl(_)));
        assert!(matches!(body[1].kind, StmtKind::Return(_)));
    } else {
        panic!("expected Lambda");
    }
}

// Compound literals
#[test]
fn test_expr_array_empty() {
    let e = expr(ExprKind::Array(vec![]));
    if let ExprKind::Array(elems) = &e.kind {
        assert!(elems.is_empty());
    }
}

#[test]
fn test_expr_array_with_elements() {
    let e = expr(ExprKind::Array(vec![int_expr(1), int_expr(2), int_expr(3)]));
    if let ExprKind::Array(elems) = &e.kind {
        assert_eq!(elems.len(), 3);
    }
}

#[test]
fn test_expr_dict_empty() {
    let e = expr(ExprKind::Dict(vec![]));
    if let ExprKind::Dict(pairs) = &e.kind {
        assert!(pairs.is_empty());
    }
}

#[test]
fn test_expr_dict_with_pairs() {
    let e = expr(ExprKind::Dict(vec![
        (expr(ExprKind::StringLit("key".to_string())), int_expr(1)),
        (expr(ExprKind::StringLit("other".to_string())), int_expr(2)),
    ]));
    if let ExprKind::Dict(pairs) = &e.kind {
        assert_eq!(pairs.len(), 2);
    }
}

// Node shorthands
#[test]
fn test_expr_get_node() {
    let e = expr(ExprKind::GetNode(spd("Player/Sprite2D".to_string())));
    if let ExprKind::GetNode(path) = &e.kind {
        assert_eq!(path.value, "Player/Sprite2D");
    }
}

#[test]
fn test_expr_unique_node() {
    let e = expr(ExprKind::UniqueNode(spd("HUD".to_string())));
    if let ExprKind::UniqueNode(name) = &e.kind {
        assert_eq!(name.value, "HUD");
    }
}

// inferred_type slot
#[test]
fn test_expr_inferred_type_none_by_default() {
    let e = int_expr(0);
    assert!(e.inferred_type.is_none());
}

#[test]
fn test_expr_inferred_type_settable() {
    let mut e = int_expr(0);
    e.inferred_type = Some(InferredType::Int);
    assert_eq!(e.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_expr_inferred_type_class() {
    let mut e = name_expr("player");
    e.inferred_type = Some(InferredType::Class("Player".to_string()));
    if let Some(InferredType::Class(name)) = &e.inferred_type {
        assert_eq!(name, "Player");
    }
}

// Nested expressions
#[test]
fn test_expr_chained_attribute_access() {
    // self.node.position
    let self_e = expr(ExprKind::SelfExpr);
    let node = expr(ExprKind::Attribute(Box::new(self_e), spd("node".to_string())));
    let pos = expr(ExprKind::Attribute(Box::new(node), spd("position".to_string())));
    if let ExprKind::Attribute(inner, attr) = &pos.kind {
        assert_eq!(attr.value, "position");
        if let ExprKind::Attribute(_, inner_attr) = &inner.kind {
            assert_eq!(inner_attr.value, "node");
        } else {
            panic!("expected inner Attribute");
        }
    }
}

#[test]
fn test_expr_nested_bin_op() {
    // (a + b) * c
    let add = expr(ExprKind::BinOp(
        Box::new(name_expr("a")),
        BinOp::Add,
        Box::new(name_expr("b")),
    ));
    let mul = expr(ExprKind::BinOp(
        Box::new(add),
        BinOp::Mul,
        Box::new(name_expr("c")),
    ));
    if let ExprKind::BinOp(_, op, _) = &mul.kind {
        assert_eq!(*op, BinOp::Mul);
    }
}

#[test]
fn test_expr_debug_clone_eq() {
    let e = int_expr(7);
    let c = e.clone();
    assert_eq!(e, c);
    let _ = format!("{e:?}");
}
