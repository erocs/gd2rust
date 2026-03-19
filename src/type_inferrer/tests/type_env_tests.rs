use super::*;

#[test]
fn test_lookup_class_var_int() {
    let result = infer_str("var health: int\n");
    assert_eq!(result.type_env.lookup("health"), Some(&InferredType::Int));
}

#[test]
fn test_lookup_class_var_float() {
    let result = infer_str("var speed: float\n");
    assert_eq!(result.type_env.lookup("speed"), Some(&InferredType::Float));
}

#[test]
fn test_lookup_field_int() {
    let result = infer_str("var health: int\n");
    assert_eq!(result.type_env.lookup_field("health"), Some(&InferredType::Int));
}

#[test]
fn test_lookup_field_float() {
    let result = infer_str("var speed: float\n");
    assert_eq!(result.type_env.lookup_field("speed"), Some(&InferredType::Float));
}

#[test]
fn test_lookup_missing_returns_none() {
    let result = infer_str("var x: int\n");
    assert_eq!(result.type_env.lookup("nonexistent"), None);
}

#[test]
fn test_lookup_field_missing_returns_none() {
    let result = infer_str("var x: int\n");
    assert_eq!(result.type_env.lookup_field("nonexistent"), None);
}

#[test]
fn test_lookup_return_type_int() {
    let result = infer_str("func foo() -> int:\n    return 0\n");
    assert_eq!(result.type_env.lookup_return_type("foo"), Some(&InferredType::Int));
}

#[test]
fn test_lookup_return_type_void() {
    let result = infer_str("func foo():\n    pass\n");
    assert_eq!(result.type_env.lookup_return_type("foo"), Some(&InferredType::Void));
}

#[test]
fn test_lookup_return_type_missing_returns_none() {
    let result = infer_str("func foo():\n    pass\n");
    assert_eq!(result.type_env.lookup_return_type("bar"), None);
}

#[test]
fn test_lookup_params_typed() {
    let result = infer_str("func add(a: int, b: int) -> int:\n    return a + b\n");
    let params = result.type_env.lookup_params("add").unwrap();
    assert_eq!(params, &[InferredType::Int, InferredType::Int]);
}

#[test]
fn test_lookup_params_empty() {
    let result = infer_str("func foo():\n    pass\n");
    let params = result.type_env.lookup_params("foo").unwrap();
    assert!(params.is_empty());
}

#[test]
fn test_lookup_params_missing_returns_none() {
    let result = infer_str("func foo():\n    pass\n");
    assert_eq!(result.type_env.lookup_params("bar"), None);
}

#[test]
fn test_lookup_params_mixed_types() {
    let result = infer_str("func move(dx: float, dy: float, steps: int):\n    pass\n");
    let params = result.type_env.lookup_params("move").unwrap();
    assert_eq!(
        params,
        &[InferredType::Float, InferredType::Float, InferredType::Int]
    );
}

#[test]
fn test_lookup_field_excludes_locals() {
    let result = infer_str("func foo():\n    var local: int = 0\n");
    assert_eq!(result.type_env.lookup_field("local"), None);
}

#[test]
fn test_multiple_vars_in_type_env() {
    let result = infer_str("var a: int\nvar b: float\n");
    assert_eq!(result.type_env.lookup("a"), Some(&InferredType::Int));
    assert_eq!(result.type_env.lookup("b"), Some(&InferredType::Float));
}

#[test]
fn test_lookup_returns_inferred_type_for_literal_var() {
    let result = infer_str("var x = 42\n");
    assert_eq!(result.type_env.lookup("x"), Some(&InferredType::Int));
}
