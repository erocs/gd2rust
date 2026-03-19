use super::*;

#[test]
fn test_randi_returns_some() {
    assert!(RustGdextApiMap.map_free_call("randi", &[]).is_some());
}

#[test]
fn test_randi_expression_contains_rand_random_i64() {
    let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    assert!(
        result.expression.contains("rand::random"),
        "expected 'rand::random' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("i64"),
        "expected 'i64' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randi_has_rand_import() {
    let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    assert!(!result.required_imports.is_empty());
    assert!(result.required_imports.iter().any(|i| i.contains("rand")));
}

#[test]
fn test_randf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("randf", &[]).is_some());
}

#[test]
fn test_randf_expression_contains_rand_random_f64() {
    let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    assert!(
        result.expression.contains("rand::random"),
        "expected 'rand::random' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("f64"),
        "expected 'f64' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randf_has_rand_import() {
    let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    assert!(!result.required_imports.is_empty());
    assert!(result.required_imports.iter().any(|i| i.contains("rand")));
}

#[test]
fn test_randi_range_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_randi_range_expression_contains_gen_range() {
    let result = RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("gen_range"),
        "expected 'gen_range' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randi_range_expression_contains_inclusive_range() {
    let result = RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("..="),
        "expected '..=' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randi_range_has_rand_rng_import() {
    let result = RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(result.required_imports.iter().any(|i| i.contains("Rng")));
}

#[test]
fn test_randf_range_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_randf_range_expression_contains_gen_range() {
    let result = RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains("gen_range"),
        "expected 'gen_range' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randf_range_has_rand_rng_import() {
    let result = RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(result.required_imports.iter().any(|i| i.contains("Rng")));
}

#[test]
fn test_seed_returns_some() {
    assert!(RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).is_some());
}

#[test]
fn test_seed_expression_contains_comment_noting_unsupported() {
    // seed() has no direct Rust rand equivalent; expression must document this
    let result = RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains("seed"),
        "expected 'seed' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randi_has_exact_rand_import() {
    let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    assert_eq!(result.required_imports[0], "use rand;");
}

#[test]
fn test_randf_has_exact_rand_import() {
    let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    assert_eq!(result.required_imports[0], "use rand;");
}

#[test]
fn test_randi_range_has_exact_rand_rng_import() {
    let result = RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert_eq!(result.required_imports[0], "use rand::Rng;");
}

#[test]
fn test_randf_range_has_exact_rand_rng_import() {
    let result = RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert_eq!(result.required_imports[0], "use rand::Rng;");
}

#[test]
fn test_seed_no_imports() {
    let result = RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).unwrap();
    assert!(result.required_imports.is_empty());
}

#[test]
fn test_seed_expression_specificity() {
    let result = RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains("not directly supported"),
        "expected 'not directly supported' in:\n{:?}",
        result.expression
    );
}
