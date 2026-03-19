use super::*;

#[test]
fn test_return_value_expr_node_inferred_type_is_some() {
    let result = infer_str("func foo() -> int:\n    return 42\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Return(Some(ref expr)) = f.body[0].kind {
        assert!(expr.inferred_type.is_some());
    } else {
        panic!("expected Return(Some(_))");
    }
}

#[test]
fn test_return_value_type_matches_declared() {
    let result = infer_str("func foo() -> float:\n    return 3.14\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Return(Some(ref expr)) = f.body[0].kind {
        assert_eq!(expr.inferred_type, Some(InferredType::Float));
    } else {
        panic!("expected Return(Some(_))");
    }
}

#[test]
fn test_return_matching_type_no_error() {
    let result = infer_str("func foo() -> int:\n    return 42\n");
    assert!(no_errors(&result));
}

#[test]
fn test_return_mismatched_type_no_hard_error() {
    // GDScript allows returning mismatched types — no hard error
    let result = infer_str("func foo() -> int:\n    return \"hello\"\n");
    assert!(no_errors(&result));
}

#[test]
fn test_return_int_literal_inferred_as_int() {
    let result = infer_str("func foo() -> int:\n    return 42\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Return(Some(ref expr)) = f.body[0].kind {
        assert_eq!(expr.inferred_type, Some(InferredType::Int));
    } else {
        panic!("expected Return(Some(_))");
    }
}
