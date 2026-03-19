use super::*;

#[test]
fn test_known_class_var_name_resolves_to_its_type() {
    let result = infer_str("var health: int\nvar x = health\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_known_float_var_name_resolves() {
    let result = infer_str("var speed: float\nvar x = speed\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

#[test]
fn test_unknown_name_emits_error() {
    let result = infer_str("func foo():\n    var x = unknown_name_xyz\n");
    assert!(has_error(&result));
}

#[test]
fn test_unknown_name_gives_variant() {
    let result = infer_str("func foo():\n    var x = unknown_name_xyz\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Variant));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_name_expr_node_inferred_type_is_some_for_known() {
    let result = infer_str("var speed: float\nvar x = speed\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
}

#[test]
fn test_name_expr_node_inferred_type_is_some_for_unknown() {
    // Even for unknown names, the Expr node gets inferred_type: Some(Variant)
    let result = infer_str("func foo():\n    var x = unknown_xyz\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert!(decl.initializer.as_ref().unwrap().inferred_type.is_some());
    } else {
        panic!("expected VarDecl");
    }
}
