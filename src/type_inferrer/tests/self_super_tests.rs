use super::*;

#[test]
fn test_self_expr_gives_current_class() {
    let result = infer_str("class_name Player\nfunc foo():\n    var x = self\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        let init = decl.initializer.as_ref().unwrap();
        assert_eq!(init.inferred_type, Some(InferredType::Class("Player".to_string())));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_super_expr_with_extends_gives_parent_class() {
    let result = infer_str("extends Node2D\nfunc foo():\n    var x = super\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        let init = decl.initializer.as_ref().unwrap();
        assert_eq!(init.inferred_type, Some(InferredType::Class("Node2D".to_string())));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_super_expr_without_extends_gives_object() {
    let result = infer_str("func foo():\n    var x = super\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        let init = decl.initializer.as_ref().unwrap();
        assert_eq!(init.inferred_type, Some(InferredType::Class("Object".to_string())));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_self_expr_node_inferred_type_is_some() {
    let result = infer_str("func foo():\n    var x = self\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        let init = decl.initializer.as_ref().unwrap();
        assert!(init.inferred_type.is_some());
    } else {
        panic!("expected VarDecl");
    }
}
