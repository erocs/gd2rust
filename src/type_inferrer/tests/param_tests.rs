use super::*;

#[test]
fn test_typed_param_int() {
    let result = infer_str("func foo(x: int):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Int));
}

#[test]
fn test_typed_param_float() {
    let result = infer_str("func foo(delta: float):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Float));
}

#[test]
fn test_typed_param_bool() {
    let result = infer_str("func foo(flag: bool):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Bool));
}

#[test]
fn test_typed_param_string() {
    let result = infer_str("func foo(name: String):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::GdString));
}

#[test]
fn test_typed_param_class() {
    let result = infer_str("func foo(node: Node):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_untyped_param_is_variant() {
    // Contract: unresolvable/unannotated → Variant
    let result = infer_str("func foo(x):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Variant));
}

#[test]
fn test_multiple_typed_params() {
    let result = infer_str("func foo(a: int, b: float):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Int));
    assert_eq!(f.params[1].inferred_type, Some(InferredType::Float));
}

#[test]
fn test_all_params_inferred_type_is_some() {
    let result = infer_str("func foo(a, b, c):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    for p in &f.params {
        assert!(p.inferred_type.is_some());
    }
}

#[test]
fn test_typed_param_vector2() {
    let result = infer_str("func foo(pos: Vector2):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.params[0].inferred_type, Some(InferredType::Vector2));
}
