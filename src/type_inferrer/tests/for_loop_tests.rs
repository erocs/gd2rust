use super::*;

#[test]
fn test_for_typed_array_loop_var_is_element_type() {
    // for x in Array[int]: x should be Int inside the body
    let result = infer_str(
        "var items: Array[int]\nfunc foo():\n    for x in items:\n        var y = x\n",
    );
    let f = result.file.items[1].as_func().unwrap();
    if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
        if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Int));
        } else {
            panic!("expected VarDecl in for body");
        }
    } else {
        panic!("expected For statement");
    }
}

#[test]
fn test_for_untyped_array_loop_var_is_variant() {
    let result = infer_str(
        "var items: Array\nfunc foo():\n    for x in items:\n        var y = x\n",
    );
    let f = result.file.items[1].as_func().unwrap();
    if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
        if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Variant));
        } else {
            panic!("expected VarDecl in for body");
        }
    } else {
        panic!("expected For statement");
    }
}

#[test]
fn test_for_range_loop_var_is_int() {
    // range(...) call → loop variable is Int
    let result = infer_str(
        "func foo():\n    for i in range(10):\n        var x = i\n",
    );
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
        if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Int));
        } else {
            panic!("expected VarDecl in for body");
        }
    } else {
        panic!("expected For statement");
    }
}

#[test]
fn test_for_dictionary_loop_var_is_variant() {
    // iterating a Dictionary yields keys → Variant
    let result = infer_str(
        "var d: Dictionary\nfunc foo():\n    for k in d:\n        var x = k\n",
    );
    let f = result.file.items[1].as_func().unwrap();
    if let crate::ast::StmtKind::For(ref for_stmt) = f.body[0].kind {
        if let crate::ast::StmtKind::VarDecl(ref decl) = for_stmt.body[0].kind {
            assert_eq!(decl.inferred_type, Some(InferredType::Variant));
        } else {
            panic!("expected VarDecl in for body");
        }
    } else {
        panic!("expected For statement");
    }
}

#[test]
fn test_for_loop_no_panic() {
    let _ = infer_str("func foo():\n    for i in range(10):\n        pass\n");
}
