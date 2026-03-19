use super::*;

#[test]
fn test_explicit_int_return() {
    let result = infer_str("func foo() -> int:\n    return 0\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Int));
}

#[test]
fn test_explicit_float_return() {
    let result = infer_str("func foo() -> float:\n    return 0.0\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Float));
}

#[test]
fn test_explicit_bool_return() {
    let result = infer_str("func foo() -> bool:\n    return true\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Bool));
}

#[test]
fn test_explicit_string_return() {
    let result = infer_str("func foo() -> String:\n    return \"\"\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::GdString));
}

#[test]
fn test_explicit_void_return() {
    let result = infer_str("func foo() -> void:\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Void));
}

#[test]
fn test_no_return_annotation_infers_void() {
    let result = infer_str("func foo():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Void));
}

#[test]
fn test_inferred_return_type_always_some() {
    let result = infer_str("func foo():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.inferred_return_type.is_some());
}

#[test]
fn test_class_return_type() {
    let result = infer_str("func get_node() -> Node:\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_typed_array_return_type() {
    let result = infer_str("func get_items() -> Array[int]:\n    return []\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(
        f.inferred_return_type,
        Some(InferredType::TypedArray(Box::new(InferredType::Int)))
    );
}

#[test]
fn test_variant_return_type() {
    let result = infer_str("func get_data() -> Variant:\n    return null\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.inferred_return_type, Some(InferredType::Variant));
}
