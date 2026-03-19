use super::*;

#[test]
fn test_abs_returns_some() {
    assert!(RustGdextApiMap.map_free_call("abs", &[InferredType::Float]).is_some());
}

#[test]
fn test_abs_expression_contains_abs_method() {
    let result = RustGdextApiMap.map_free_call("abs", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".abs()"),
        "expected '.abs()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_min_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "min",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_min_expression_contains_min_method() {
    let result = RustGdextApiMap.map_free_call(
        "min",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".min("),
        "expected '.min(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_max_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "max",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_max_expression_contains_max_method() {
    let result = RustGdextApiMap.map_free_call(
        "max",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".max("),
        "expected '.max(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_clamp_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "clamp",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_clamp_expression_contains_clamp_method() {
    let result = RustGdextApiMap.map_free_call(
        "clamp",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".clamp("),
        "expected '.clamp(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_floor_returns_some() {
    assert!(RustGdextApiMap.map_free_call("floor", &[InferredType::Float]).is_some());
}

#[test]
fn test_floor_expression_contains_floor_method() {
    let result = RustGdextApiMap.map_free_call("floor", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".floor()"),
        "expected '.floor()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_ceil_returns_some() {
    assert!(RustGdextApiMap.map_free_call("ceil", &[InferredType::Float]).is_some());
}

#[test]
fn test_ceil_expression_contains_ceil_method() {
    let result = RustGdextApiMap.map_free_call("ceil", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".ceil()"),
        "expected '.ceil()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_round_returns_some() {
    assert!(RustGdextApiMap.map_free_call("round", &[InferredType::Float]).is_some());
}

#[test]
fn test_round_expression_contains_round_method() {
    let result = RustGdextApiMap.map_free_call("round", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".round()"),
        "expected '.round()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_sqrt_returns_some() {
    assert!(RustGdextApiMap.map_free_call("sqrt", &[InferredType::Float]).is_some());
}

#[test]
fn test_sqrt_expression_contains_sqrt_method() {
    let result = RustGdextApiMap.map_free_call("sqrt", &[InferredType::Float]).unwrap();
    assert!(
        result.expression.contains(".sqrt()"),
        "expected '.sqrt()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_pow_float_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_pow_float_expression_contains_powf() {
    let result = RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".powf("),
        "expected '.powf(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_pow_int_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_pow_int_expression_contains_powf() {
    // pow always uses .powf() — GDScript pow() always returns float
    let result = RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains(".powf("),
        "expected '.powf(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_pow_int_expression_contains_f64_cast() {
    // int args are cast to f64: (base as f64).powf(exp as f64)
    let result = RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("as f64"),
        "expected 'as f64' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_pow_float_int_uses_powf() {
    assert!(RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Float, InferredType::Int],
    ).is_some());
}

#[test]
fn test_pow_float_int_expression_contains_powf() {
    let result = RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Float, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains(".powf("),
        "expected '.powf(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_pow_float_int_expression_contains_f64_cast() {
    // int exponent is cast: .powf(exp as f64)
    let result = RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Float, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("as f64"),
        "expected 'as f64' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_pow_int_float_uses_powf() {
    // pow(Int, Float) — base is cast to f64
    let result = RustGdextApiMap.map_free_call(
        "pow",
        &[InferredType::Int, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains(".powf("),
        "expected '.powf(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_math_functions_have_no_imports() {
    for name in ["abs", "floor", "ceil", "round", "sqrt"] {
        let result = RustGdextApiMap
            .map_free_call(name, &[InferredType::Float])
            .unwrap_or_else(|| panic!("{name} should return Some"));
        assert!(result.required_imports.is_empty(), "{name} should have no imports");
    }
}
