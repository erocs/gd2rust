use super::*;

#[test]
fn test_await_expr_gives_variant() {
    // Signal/coroutine return types are not statically known → Variant
    let result = infer_str("func foo():\n    var x = await signal_done\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        let init = decl.initializer.as_ref().unwrap();
        assert_eq!(init.inferred_type, Some(InferredType::Variant));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_await_expr_node_inferred_type_is_some() {
    let result = infer_str("func foo():\n    var x = await signal_done\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        let init = decl.initializer.as_ref().unwrap();
        assert!(init.inferred_type.is_some());
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_await_no_panic() {
    let _ = infer_str("func foo():\n    await signal_done\n");
}

#[test]
fn test_await_marks_func_coroutine() {
    // Parser marks is_coroutine; inferrer preserves it
    let result = infer_str("func foo():\n    await signal_done\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_coroutine);
}
