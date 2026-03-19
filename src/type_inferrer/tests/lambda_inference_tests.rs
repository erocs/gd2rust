use super::*;

#[test]
fn test_lambda_has_callable_type() {
    let result = infer_str("var f = func(): return 0\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Callable));
}

#[test]
fn test_lambda_without_await_not_coroutine() {
    let result = infer_str("var f = func(): return 0\n");
    let v = result.file.items[0].as_class_var().unwrap();
    let expr = v.default_value.as_ref().unwrap();
    if let crate::ast::ExprKind::Lambda { is_coroutine, .. } = &expr.kind {
        assert!(!is_coroutine);
    } else {
        panic!("expected Lambda expr");
    }
}

#[test]
fn test_lambda_with_await_is_coroutine() {
    let result = infer_str("var f = func(): await signal_done\n");
    let v = result.file.items[0].as_class_var().unwrap();
    let expr = v.default_value.as_ref().unwrap();
    if let crate::ast::ExprKind::Lambda { is_coroutine, .. } = &expr.kind {
        assert!(is_coroutine);
    } else {
        panic!("expected Lambda expr");
    }
}

#[test]
fn test_lambda_expr_node_inferred_type_is_some() {
    let result = infer_str("var f = func(): pass\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
}

#[test]
fn test_lambda_no_panic() {
    let _ = infer_str("var f = func(x: int, y: float): return x + y\n");
}
