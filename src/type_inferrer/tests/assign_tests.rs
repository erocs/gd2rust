use super::*;

#[test]
fn test_assign_rhs_expr_node_inferred_type_is_some() {
    let result = infer_str("func foo():\n    var x: int\n    x = 42\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Assign(ref assign) = f.body[1].kind {
        assert!(assign.value.inferred_type.is_some());
    } else {
        panic!("expected Assign");
    }
}

#[test]
fn test_augassign_rhs_expr_node_inferred_type_is_some() {
    let result = infer_str("func foo():\n    var x: int = 0\n    x += 1\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::AugAssign(ref aug) = f.body[1].kind {
        assert!(aug.value.inferred_type.is_some());
    } else {
        panic!("expected AugAssign");
    }
}

#[test]
fn test_assign_no_type_mismatch_error() {
    // GDScript is dynamic — assigning a string to an int var is not a hard error
    let result = infer_str("func foo():\n    var x: int = 0\n    x = \"hello\"\n");
    assert!(no_errors(&result));
}

#[test]
fn test_augassign_no_error_for_int_plus_int() {
    let result = infer_str("func foo():\n    var x: int = 0\n    x += 1\n");
    assert!(no_errors(&result));
}

#[test]
fn test_assign_target_expr_node_inferred_type_is_some() {
    let result = infer_str("func foo():\n    var x: int\n    x = 1\n");
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Assign(ref assign) = f.body[1].kind {
        assert!(assign.target.inferred_type.is_some());
    } else {
        panic!("expected Assign");
    }
}
