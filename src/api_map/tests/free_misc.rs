use super::*;

// ── smoothstep ────────────────────────────────────────────────────────────────

#[test]
fn test_smoothstep_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call(
                "smoothstep",
                &[InferredType::Float, InferredType::Float, InferredType::Float]
            )
            .is_some()
    );
}

#[test]
fn test_smoothstep_expression_contains_smoothstep() {
    let r = RustGdextApiMap
        .map_free_call(
            "smoothstep",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        )
        .unwrap();
    assert!(
        r.expression.contains("smoothstep"),
        "expected 'smoothstep' in: {:?}", r.expression
    );
}

#[test]
fn test_smoothstep_expression_references_three_args() {
    let r = RustGdextApiMap
        .map_free_call(
            "smoothstep",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        )
        .unwrap();
    assert!(
        r.expression.contains("{0}") && r.expression.contains("{1}") && r.expression.contains("{2}"),
        "smoothstep must reference all three args: {:?}", r.expression
    );
}

// ── ease ──────────────────────────────────────────────────────────────────────

#[test]
fn test_ease_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("ease", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_ease_expression_contains_ease() {
    let r = RustGdextApiMap
        .map_free_call("ease", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("ease"),
        "expected 'ease' in: {:?}", r.expression
    );
}

// ── nearest_po2 ───────────────────────────────────────────────────────────────

#[test]
fn test_nearest_po2_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("nearest_po2", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_nearest_po2_expression_contains_power_of_two_concept() {
    let r = RustGdextApiMap
        .map_free_call("nearest_po2", &[InferredType::Int])
        .unwrap();
    // Could map to next_power_of_two(), nearest_po2, or similar
    assert!(
        r.expression.contains("power_of_two") || r.expression.contains("nearest_po2"),
        "expected power-of-two concept in: {:?}", r.expression
    );
}

// ── hash ──────────────────────────────────────────────────────────────────────

#[test]
fn test_hash_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("hash", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_hash_expression_references_arg() {
    let r = RustGdextApiMap
        .map_free_call("hash", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "hash must reference its arg: {:?}", r.expression
    );
}

// ── var_to_str ────────────────────────────────────────────────────────────────

#[test]
fn test_var_to_str_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("var_to_str", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_var_to_str_expression_references_arg() {
    let r = RustGdextApiMap
        .map_free_call("var_to_str", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "var_to_str must reference its arg: {:?}", r.expression
    );
}

// ── str_to_var ────────────────────────────────────────────────────────────────

#[test]
fn test_str_to_var_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("str_to_var", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_str_to_var_expression_references_arg() {
    let r = RustGdextApiMap
        .map_free_call("str_to_var", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "str_to_var must reference its arg: {:?}", r.expression
    );
}

// ── no spurious imports ───────────────────────────────────────────────────────

#[test]
fn test_misc_free_calls_have_no_imports() {
    let cases: &[(&str, &[InferredType])] = &[
        ("smoothstep", &[InferredType::Float, InferredType::Float, InferredType::Float]),
        ("ease",       &[InferredType::Float, InferredType::Float]),
        ("nearest_po2", &[InferredType::Int]),
        ("hash",       &[InferredType::Variant]),
        ("var_to_str", &[InferredType::Variant]),
        ("str_to_var", &[InferredType::GdString]),
    ];
    for (name, args) in cases {
        let r = RustGdextApiMap
            .map_free_call(name, args)
            .unwrap_or_else(|| panic!("{name} must be mapped"));
        assert!(r.required_imports.is_empty(), "{name} should have no imports");
    }
}
