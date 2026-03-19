use super::*;

#[test]
fn test_unknown_function_returns_none() {
    assert!(RustGdextApiMap.map_free_call("my_custom_func", &[]).is_none());
}

#[test]
fn test_user_defined_func_returns_none() {
    assert!(RustGdextApiMap.map_free_call("take_damage", &[InferredType::Int]).is_none());
}

#[test]
fn test_empty_name_returns_none() {
    assert!(RustGdextApiMap.map_free_call("", &[]).is_none());
}

#[test]
fn test_nearly_matching_name_returns_none() {
    // "prints" is not "print"
    assert!(RustGdextApiMap.map_free_call("prints", &[InferredType::Int]).is_none());
}

#[test]
fn test_uppercase_name_returns_none() {
    // GDScript built-in names are lowercase
    assert!(RustGdextApiMap.map_free_call("Print", &[InferredType::Int]).is_none());
}
