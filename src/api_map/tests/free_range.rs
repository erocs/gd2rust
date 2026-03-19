use super::*;

#[test]
fn test_range_one_arg_returns_some() {
    assert!(RustGdextApiMap.map_free_call("range", &[InferredType::Int]).is_some());
}

#[test]
fn test_range_one_arg_expression_contains_range_operator() {
    let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains(".."),
        "expected '..' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_range_one_arg_expression_starts_with_zero() {
    let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains("0.."),
        "expected '0..' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_range_two_args_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "range",
        &[InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_range_two_args_expression_contains_range_operator() {
    let result = RustGdextApiMap.map_free_call(
        "range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains(".."),
        "expected '..' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_range_three_args_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "range",
        &[InferredType::Int, InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_range_three_args_expression_contains_step_by() {
    let result = RustGdextApiMap.map_free_call(
        "range",
        &[InferredType::Int, InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("step_by"),
        "expected 'step_by' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_range_no_imports() {
    let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]).unwrap();
    assert!(result.required_imports.is_empty());
}
