use super::*;

#[test]
fn test_randi_returns_some() {
    assert!(RustGdextApiMap.map_free_call("randi", &[]).is_some());
}

#[test]
fn test_randi_expression_uses_godot_global() {
    let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    assert!(
        result.expression.contains("godot::global::randi()"),
        "expected 'godot::global::randi()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randi_has_no_rand_import() {
    let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    assert!(
        result.required_imports.is_empty(),
        "randi must not require any import (uses godot::global): {:?}",
        result.required_imports
    );
}

#[test]
fn test_randf_returns_some() {
    assert!(RustGdextApiMap.map_free_call("randf", &[]).is_some());
}

#[test]
fn test_randf_expression_uses_godot_global() {
    let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    assert!(
        result.expression.contains("godot::global::randf()"),
        "expected 'godot::global::randf()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randf_has_no_rand_import() {
    let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    assert!(
        result.required_imports.is_empty(),
        "randf must not require any import (uses godot::global): {:?}",
        result.required_imports
    );
}

#[test]
fn test_randi_range_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_randi_range_expression_uses_godot_global() {
    let result = RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("godot::global::randi_range("),
        "expected 'godot::global::randi_range(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randi_range_has_no_rand_import() {
    let result = RustGdextApiMap.map_free_call(
        "randi_range",
        &[InferredType::Int, InferredType::Int],
    ).unwrap();
    assert!(
        result.required_imports.is_empty(),
        "randi_range must not require any import (uses godot::global): {:?}",
        result.required_imports
    );
}

#[test]
fn test_randf_range_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).is_some());
}

#[test]
fn test_randf_range_expression_uses_godot_global() {
    let result = RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains("godot::global::randf_range("),
        "expected 'godot::global::randf_range(' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_randf_range_has_no_rand_import() {
    let result = RustGdextApiMap.map_free_call(
        "randf_range",
        &[InferredType::Float, InferredType::Float],
    ).unwrap();
    assert!(
        result.required_imports.is_empty(),
        "randf_range must not require any import (uses godot::global): {:?}",
        result.required_imports
    );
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
