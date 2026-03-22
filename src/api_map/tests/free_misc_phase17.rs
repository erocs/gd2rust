use super::*;

// ── lerp_angle ────────────────────────────────────────────────────────────────

#[test]
fn test_lerp_angle_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("lerp_angle", &[InferredType::Float, InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_lerp_angle_expression_is_non_empty() {
    let r = RustGdextApiMap
        .map_free_call("lerp_angle", &[InferredType::Float, InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(!r.expression.is_empty(), "lerp_angle expression must not be empty");
}

// ── remap ─────────────────────────────────────────────────────────────────────

#[test]
fn test_remap_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("remap", &[
                InferredType::Float, InferredType::Float, InferredType::Float,
                InferredType::Float, InferredType::Float,
            ])
            .is_some()
    );
}

#[test]
fn test_remap_expression_references_five_args() {
    let r = RustGdextApiMap
        .map_free_call("remap", &[
            InferredType::Float, InferredType::Float, InferredType::Float,
            InferredType::Float, InferredType::Float,
        ])
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{4}"),
        "remap must reference all five args: {:?}", r.expression
    );
}

// ── char ──────────────────────────────────────────────────────────────────────

#[test]
fn test_char_returns_some() {
    assert!(
        RustGdextApiMap.map_free_call("char", &[InferredType::Int]).is_some()
    );
}

#[test]
fn test_char_expression_references_arg() {
    let r = RustGdextApiMap.map_free_call("char", &[InferredType::Int]).unwrap();
    assert!(
        r.expression.contains("{0}"),
        "char must reference its arg: {:?}", r.expression
    );
}

// ── ord ───────────────────────────────────────────────────────────────────────

#[test]
fn test_ord_returns_some() {
    assert!(
        RustGdextApiMap.map_free_call("ord", &[InferredType::GdString]).is_some()
    );
}

#[test]
fn test_ord_expression_references_arg() {
    let r = RustGdextApiMap.map_free_call("ord", &[InferredType::GdString]).unwrap();
    assert!(
        r.expression.contains("{0}"),
        "ord must reference its arg: {:?}", r.expression
    );
}

// ── bytes_to_var ──────────────────────────────────────────────────────────────

#[test]
fn test_bytes_to_var_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("bytes_to_var", &[InferredType::PackedByteArray])
            .is_some()
    );
}

#[test]
fn test_bytes_to_var_expression_contains_bytes_to_var() {
    let r = RustGdextApiMap
        .map_free_call("bytes_to_var", &[InferredType::PackedByteArray])
        .unwrap();
    assert!(
        r.expression.contains("bytes_to_var"),
        "expected 'bytes_to_var' in: {:?}", r.expression
    );
}

// ── var_to_bytes ──────────────────────────────────────────────────────────────

#[test]
fn test_var_to_bytes_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("var_to_bytes", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_var_to_bytes_expression_contains_var_to_bytes() {
    let r = RustGdextApiMap
        .map_free_call("var_to_bytes", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("var_to_bytes"),
        "expected 'var_to_bytes' in: {:?}", r.expression
    );
}

// ── type_string ───────────────────────────────────────────────────────────────

#[test]
fn test_type_string_returns_some() {
    assert!(
        RustGdextApiMap.map_free_call("type_string", &[InferredType::Int]).is_some()
    );
}

#[test]
fn test_type_string_expression_contains_type_string() {
    let r = RustGdextApiMap.map_free_call("type_string", &[InferredType::Int]).unwrap();
    assert!(
        r.expression.contains("type_string"),
        "expected 'type_string' in: {:?}", r.expression
    );
}

// ── is_same ───────────────────────────────────────────────────────────────────

#[test]
fn test_is_same_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("is_same", &[InferredType::Variant, InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_is_same_expression_references_both_args() {
    let r = RustGdextApiMap
        .map_free_call("is_same", &[InferredType::Variant, InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{1}"),
        "is_same must reference both args: {:?}", r.expression
    );
}
