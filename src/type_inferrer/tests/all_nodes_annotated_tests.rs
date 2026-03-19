use super::*;

#[test]
fn test_class_var_inferred_type_is_some() {
    let result = infer_str("var x = 1\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert!(v.inferred_type.is_some());
}

#[test]
fn test_class_var_no_init_inferred_type_is_some() {
    let result = infer_str("var x: int\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert!(v.inferred_type.is_some());
}

#[test]
fn test_const_inferred_type_is_some() {
    let result = infer_str("const C = 42\n");
    let c = result.file.items[0].as_const().unwrap();
    assert!(c.inferred_type.is_some());
}

#[test]
fn test_func_inferred_return_type_is_some() {
    let result = infer_str("func foo():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.inferred_return_type.is_some());
}

#[test]
fn test_typed_param_inferred_type_is_some() {
    let result = infer_str("func foo(x: int):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.params[0].inferred_type.is_some());
}

#[test]
fn test_untyped_param_inferred_type_is_some() {
    let result = infer_str("func foo(x):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.params[0].inferred_type.is_some());
}

#[test]
fn test_multiple_class_vars_all_some() {
    let result = infer_str("var a: int\nvar b: float\nvar c: bool\n");
    for item in &result.file.items {
        if let Some(v) = item.as_class_var() {
            assert!(
                v.inferred_type.is_some(),
                "inferred_type was None for {}",
                v.name.value
            );
        }
    }
}

#[test]
fn test_multiple_funcs_all_have_return_type() {
    let result = infer_str(
        "func foo():\n    pass\nfunc bar() -> int:\n    return 1\n",
    );
    for item in &result.file.items {
        if let Some(f) = item.as_func() {
            assert!(
                f.inferred_return_type.is_some(),
                "inferred_return_type was None for {}",
                f.name.value
            );
        }
    }
}
