use super::*;

#[test]
fn test_unknown_method_on_class_returns_none() {
    assert!(RustGdextApiMap.map_method_call(
        &InferredType::Class("Player".into()),
        "take_damage",
        &[InferredType::Int],
    ).is_none());
}

#[test]
fn test_unknown_method_on_input_returns_none() {
    // A method not present in the Input API returns None (no singleton dispatch for Input)
    assert!(RustGdextApiMap.map_method_call(
        &InferredType::Class("Input".into()),
        "xyzzy_not_a_real_method",
        &[],
    ).is_none());
}

#[test]
fn test_unknown_method_on_int_type_returns_none() {
    assert!(RustGdextApiMap.map_method_call(
        &InferredType::Int,
        "some_method",
        &[],
    ).is_none());
}

#[test]
fn test_known_free_name_is_not_a_method() {
    // "print" is a free function, not a method; unknown on class receiver
    assert!(RustGdextApiMap.map_method_call(
        &InferredType::Class("Node".into()),
        "print",
        &[InferredType::GdString],
    ).is_none());
}
