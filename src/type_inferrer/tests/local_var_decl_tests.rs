use super::*;

#[test]
fn test_local_var_int_initializer_gives_int() {
    let result = infer_str("func foo():\n    var x = 5\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Int));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_local_var_float_initializer_gives_float() {
    let result = infer_str("func foo():\n    var x = 3.14\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Float));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_local_var_type_annotation_gives_annotated_type() {
    let result = infer_str("func foo():\n    var x: float\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Float));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_local_var_annotation_wins_over_init() {
    // `var x: float = 1` — annotation takes priority over literal type
    let result = infer_str("func foo():\n    var x: float = 1\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Float));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_local_var_untyped_no_init_is_variant() {
    let result = infer_str("func foo():\n    var x\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Variant));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_local_var_walrus_float() {
    let result = infer_str("func foo():\n    var x := 3.14\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Float));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_local_var_inferred_type_always_some() {
    let result = infer_str("func foo():\n    var x = 1\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert!(decl.inferred_type.is_some());
    } else {
        panic!("expected VarDecl");
    }
}
