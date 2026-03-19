use super::*;

#[test]
fn test_print_zero_args_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print", &[]).is_some());
}

#[test]
fn test_print_zero_args_expression_contains_godot_print() {
    let result = RustGdextApiMap.map_free_call("print", &[]).unwrap();
    assert!(
        result.expression.contains("godot_print!"),
        "expected 'godot_print!' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_print_single_arg_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print", &[InferredType::Int]).is_some());
}

#[test]
fn test_print_single_arg_expression_contains_godot_print() {
    let result = RustGdextApiMap.map_free_call("print", &[InferredType::Int]).unwrap();
    assert!(
        result.expression.contains("godot_print!"),
        "expected 'godot_print!' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_print_single_arg_no_imports() {
    let result = RustGdextApiMap.map_free_call("print", &[InferredType::Int]).unwrap();
    assert!(result.required_imports.is_empty());
}

#[test]
fn test_print_two_args_returns_some() {
    let result = RustGdextApiMap.map_free_call(
        "print",
        &[InferredType::Int, InferredType::GdString],
    );
    assert!(result.is_some());
}

#[test]
fn test_print_two_args_expression_contains_godot_print() {
    let result = RustGdextApiMap.map_free_call(
        "print",
        &[InferredType::Int, InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("godot_print!"),
        "expected 'godot_print!' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_print_three_args_returns_some() {
    let result = RustGdextApiMap.map_free_call(
        "print",
        &[InferredType::Int, InferredType::Float, InferredType::Bool],
    );
    assert!(result.is_some());
}

#[test]
fn test_printerr_returns_some() {
    assert!(RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).is_some());
}

#[test]
fn test_printerr_expression_contains_godot_error() {
    let result = RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).unwrap();
    assert!(
        result.expression.contains("godot_error!"),
        "expected 'godot_error!' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_printerr_no_imports() {
    let result = RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).unwrap();
    assert!(result.required_imports.is_empty());
}

#[test]
fn test_push_error_returns_some() {
    assert!(RustGdextApiMap.map_free_call("push_error", &[InferredType::GdString]).is_some());
}

#[test]
fn test_push_error_expression_contains_godot_error() {
    let result = RustGdextApiMap.map_free_call("push_error", &[InferredType::GdString]).unwrap();
    assert!(
        result.expression.contains("godot_error!"),
        "expected 'godot_error!' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_push_warning_returns_some() {
    assert!(RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).is_some());
}

#[test]
fn test_push_warning_expression_contains_godot_warn() {
    let result = RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).unwrap();
    assert!(
        result.expression.contains("godot_warn!"),
        "expected 'godot_warn!' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_push_warning_no_imports() {
    let result = RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).unwrap();
    assert!(result.required_imports.is_empty());
}

#[test]
fn test_push_error_no_imports() {
    let result = RustGdextApiMap.map_free_call("push_error", &[InferredType::GdString]).unwrap();
    assert!(result.required_imports.is_empty());
}

#[test]
fn test_printerr_two_args_returns_some() {
    assert!(RustGdextApiMap.map_free_call(
        "printerr",
        &[InferredType::GdString, InferredType::Int],
    ).is_some());
}
