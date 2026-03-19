use super::*;

#[test]
fn test_sin_returns_some() {
    assert!(RustGdextApiMap.map_free_call("sin", &[InferredType::Float]).is_some());
}

#[test]
fn test_sin_expression_contains_sin_method() {
    let result = RustGdextApiMap.map_free_call("sin", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".sin()"),
        "expected '.sin()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_cos_returns_some() {
    assert!(RustGdextApiMap.map_free_call("cos", &[InferredType::Float]).is_some());
}

#[test]
fn test_cos_expression_contains_cos_method() {
    let result = RustGdextApiMap.map_free_call("cos", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".cos()"),
        "expected '.cos()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_tan_returns_some() {
    assert!(RustGdextApiMap.map_free_call("tan", &[InferredType::Float]).is_some());
}

#[test]
fn test_tan_expression_contains_tan_method() {
    let result = RustGdextApiMap.map_free_call("tan", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".tan()"),
        "expected '.tan()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_atan2_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "atan2",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_atan2_expression_contains_atan2_method() {
    let result = RustGdextApiMap.map_free_call(
        "atan2",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".atan2("),
        "expected '.atan2(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_trig_functions_have_no_imports() {
    for name in ["sin", "cos", "tan"] {
        let result = RustGdextApiMap
            .map_free_call(name, &[InferredType::Float])
            .unwrap_or_else(|| panic!("{name} should return Some"));
        assert!(result.required_imports.is_empty(), "{name} should have no imports");
    }
}

#[test]
fn test_atan2_has_no_imports() {
    let result = RustGdextApiMap.map_free_call(
        "atan2",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(result.required_imports.is_empty());
}
