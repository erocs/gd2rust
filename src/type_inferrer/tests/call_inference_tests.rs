use super::*;

#[test]
fn test_call_known_local_func_gives_return_type() {
    let result = infer_str(
        "func get_count() -> int:\n    return 0\n\nvar x = get_count()\n",
    );
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

#[test]
fn test_call_local_func_float_return() {
    let result = infer_str(
        "func get_speed() -> float:\n    return 0.0\n\nvar x = get_speed()\n",
    );
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

#[test]
fn test_call_unknown_func_emits_error() {
    let result = infer_str("func foo():\n    var x = totally_unknown_func_xyz()\n");
    assert!(has_error(&result));
}

#[test]
fn test_call_unknown_func_gives_variant() {
    let result = infer_str("func foo():\n    var x = totally_unknown_func_xyz()\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::VarDecl(ref decl) = f.body[0].kind {
        assert_eq!(decl.inferred_type, Some(InferredType::Variant));
    } else {
        panic!("expected VarDecl");
    }
}

#[test]
fn test_call_arity_mismatch_too_few_emits_error() {
    let result = infer_str(
        "func add(a: int, b: int) -> int:\n    return a + b\n\nfunc test():\n    add(1)\n",
    );
    assert!(has_error(&result));
}

#[test]
fn test_call_arity_mismatch_too_many_emits_error() {
    let result = infer_str(
        "func add(a: int) -> int:\n    return a\n\nfunc test():\n    add(1, 2, 3)\n",
    );
    assert!(has_error(&result));
}

#[test]
fn test_call_expr_node_inferred_type_is_some() {
    let result = infer_str(
        "func get_val() -> float:\n    return 0.0\n\nvar x = get_val()\n",
    );
    let v = result.file.items[1].as_class_var().unwrap();
    assert!(v.default_value.as_ref().unwrap().inferred_type.is_some());
}
