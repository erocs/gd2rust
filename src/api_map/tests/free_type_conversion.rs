use super::*;

#[test]
fn test_str_returns_some() {
    assert!(RustGdextApiMap.map_free_call("str", &[InferredType::Int]).is_some());
}

#[test]
fn test_str_expression_contains_to_string() {
    let result = RustGdextApiMap.map_free_call("str", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains(".to_string()"),
        "expected '.to_string()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_int_returns_some() {
    assert!(RustGdextApiMap.map_free_call("int", &[InferredType::Float]).is_some());
}

#[test]
fn test_int_expression_contains_as_i64() {
    let result = RustGdextApiMap.map_free_call("int", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains("as i64"),
        "expected 'as i64' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_float_returns_some() {
    assert!(RustGdextApiMap.map_free_call("float", &[InferredType::Int]).is_some());
}

#[test]
fn test_float_expression_contains_as_f64() {
    let result = RustGdextApiMap.map_free_call("float", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains("as f64"),
        "expected 'as f64' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_typeof_returns_some() {
    assert!(RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).is_some());
}

#[test]
fn test_typeof_expression_contains_get_type() {
    let result = RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).unwrap();
    assert!(
        result.expression.contains(".get_type()"),
        "expected '.get_type()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_is_instance_valid_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "is_instance_valid",
        &[InferredType::Class("Node".into())],
    ).is_some());
}

#[test]
fn test_is_instance_valid_expression_contains_is_instance_valid() {
    let result = RustGdextApiMap.map_free_call(
        "is_instance_valid",
        &[InferredType::Class("Node".into())],
    ).unwrap();
    assert!(
        result.expression.contains(".is_instance_valid()"),
        "expected '.is_instance_valid()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_type_conversion_functions_have_no_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("str",   &[InferredType::Int]),
        ("int",   &[InferredType::Float]),
        ("float", &[InferredType::Int]),
    ];
    for (name, args) in cases {
        let result = RustGdextApiMap
            .map_free_call(name, args)
            .unwrap_or_else(|| panic!("{name} should return Some"));
        assert!(result.required_imports.is_empty(), "{name} should have no imports");
    }
}

#[test]
fn test_typeof_no_imports() {
    let result = RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).unwrap();
    assert!(result.required_imports.is_empty());
}

#[test]
fn test_is_instance_valid_no_imports() {
    let result = RustGdextApiMap.map_free_call(
        "is_instance_valid",
        &[InferredType::Class("Node".into())],
    ).unwrap();
    assert!(result.required_imports.is_empty());
}
