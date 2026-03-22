use super::*;

// ── is_instance_of ────────────────────────────────────────────────────────────

#[test]
fn test_is_instance_of_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("is_instance_of", &[InferredType::Variant, InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_is_instance_of_expression_is_non_empty() {
    let r = RustGdextApiMap
        .map_free_call("is_instance_of", &[InferredType::Variant, InferredType::Variant])
        .unwrap();
    assert!(!r.expression.is_empty(), "is_instance_of expression must not be empty");
}

// ── is_instance_id_valid ──────────────────────────────────────────────────────

#[test]
fn test_is_instance_id_valid_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("is_instance_id_valid", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_is_instance_id_valid_expression_references_arg() {
    let r = RustGdextApiMap
        .map_free_call("is_instance_id_valid", &[InferredType::Int])
        .unwrap();
    assert!(r.expression.contains("{0}"), "is_instance_id_valid must reference its arg: {:?}", r.expression);
}

// ── Color8 ────────────────────────────────────────────────────────────────────

#[test]
fn test_color8_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("Color8", &[InferredType::Int, InferredType::Int, InferredType::Int, InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_color8_expression_references_four_args() {
    let r = RustGdextApiMap
        .map_free_call("Color8", &[InferredType::Int, InferredType::Int, InferredType::Int, InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{3}"),
        "Color8 must reference all four args: {:?}", r.expression
    );
}

// ── error_string ──────────────────────────────────────────────────────────────

#[test]
fn test_error_string_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("error_string", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_error_string_expression_references_arg() {
    let r = RustGdextApiMap
        .map_free_call("error_string", &[InferredType::Int])
        .unwrap();
    assert!(r.expression.contains("{0}"), "error_string must reference its arg: {:?}", r.expression);
}

// ── randomize ─────────────────────────────────────────────────────────────────

#[test]
fn test_randomize_returns_some() {
    assert!(RustGdextApiMap.map_free_call("randomize", &[]).is_some());
}

#[test]
fn test_randomize_expression_is_non_empty() {
    let r = RustGdextApiMap.map_free_call("randomize", &[]).unwrap();
    assert!(!r.expression.is_empty(), "randomize expression must not be empty");
}

// ── print_stack ───────────────────────────────────────────────────────────────

#[test]
fn test_print_stack_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print_stack", &[]).is_some());
}

#[test]
fn test_print_stack_expression_is_non_empty() {
    let r = RustGdextApiMap.map_free_call("print_stack", &[]).unwrap();
    assert!(!r.expression.is_empty(), "print_stack expression must not be empty");
}

// ── printraw ──────────────────────────────────────────────────────────────────

#[test]
fn test_printraw_returns_some() {
    assert!(RustGdextApiMap.map_free_call("printraw", &[InferredType::GdString]).is_some());
}

#[test]
fn test_printraw_expression_is_non_empty() {
    let r = RustGdextApiMap.map_free_call("printraw", &[InferredType::GdString]).unwrap();
    assert!(!r.expression.is_empty(), "printraw expression must not be empty");
}

// ── bytes_to_var_with_objects ─────────────────────────────────────────────────

#[test]
fn test_bytes_to_var_with_objects_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("bytes_to_var_with_objects", &[InferredType::PackedByteArray])
            .is_some()
    );
}

#[test]
fn test_bytes_to_var_with_objects_expression_references_arg() {
    let r = RustGdextApiMap
        .map_free_call("bytes_to_var_with_objects", &[InferredType::PackedByteArray])
        .unwrap();
    assert!(r.expression.contains("{0}"), "bytes_to_var_with_objects must reference its arg: {:?}", r.expression);
}
