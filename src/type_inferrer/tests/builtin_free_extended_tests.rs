use super::*;

// Phase 13 extended math + Phase 14 misc builtins — currently missing from
// is_builtin() / builtin_ret() in type_inferrer/mod.rs.
//
// These tests will FAIL until Phase 14 adds the missing entries.

// ── asin ──────────────────────────────────────────────────────────────────────

#[test]
fn test_asin_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = asin(0.5)\n");
    assert!(no_errors(&result), "asin should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_asin_return_type_is_float() {
    let result = infer_str("var _y = asin(0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── acos ──────────────────────────────────────────────────────────────────────

#[test]
fn test_acos_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = acos(0.5)\n");
    assert!(no_errors(&result), "acos should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_acos_return_type_is_float() {
    let result = infer_str("var _y = acos(0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── atan ──────────────────────────────────────────────────────────────────────

#[test]
fn test_atan_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = atan(1.0)\n");
    assert!(no_errors(&result), "atan should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_atan_return_type_is_float() {
    let result = infer_str("var _y = atan(1.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── log ───────────────────────────────────────────────────────────────────────

#[test]
fn test_log_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = log(2.0)\n");
    assert!(no_errors(&result), "log should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_log_return_type_is_float() {
    let result = infer_str("var _y = log(2.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── exp ───────────────────────────────────────────────────────────────────────

#[test]
fn test_exp_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = exp(1.0)\n");
    assert!(no_errors(&result), "exp should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_exp_return_type_is_float() {
    let result = infer_str("var _y = exp(1.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── is_inf ────────────────────────────────────────────────────────────────────

#[test]
fn test_is_inf_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = is_inf(1.0)\n");
    assert!(no_errors(&result), "is_inf should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_is_inf_return_type_is_bool() {
    let result = infer_str("var _y = is_inf(1.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

// ── fmod ──────────────────────────────────────────────────────────────────────

#[test]
fn test_fmod_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = fmod(5.0, 3.0)\n");
    assert!(no_errors(&result), "fmod should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_fmod_return_type_is_float() {
    let result = infer_str("var _y = fmod(5.0, 3.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── fposmod ───────────────────────────────────────────────────────────────────

#[test]
fn test_fposmod_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = fposmod(5.0, 3.0)\n");
    assert!(no_errors(&result), "fposmod should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_fposmod_return_type_is_float() {
    let result = infer_str("var _y = fposmod(5.0, 3.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── inverse_lerp ──────────────────────────────────────────────────────────────

#[test]
fn test_inverse_lerp_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = inverse_lerp(0.0, 1.0, 0.5)\n");
    assert!(no_errors(&result), "inverse_lerp should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_inverse_lerp_return_type_is_float() {
    let result = infer_str("var _y = inverse_lerp(0.0, 1.0, 0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── is_equal_approx ───────────────────────────────────────────────────────────

#[test]
fn test_is_equal_approx_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = is_equal_approx(1.0, 1.0001)\n");
    assert!(no_errors(&result), "is_equal_approx should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_is_equal_approx_return_type_is_bool() {
    let result = infer_str("var _y = is_equal_approx(1.0, 1.0001)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

// ── is_zero_approx ────────────────────────────────────────────────────────────

#[test]
fn test_is_zero_approx_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = is_zero_approx(0.00001)\n");
    assert!(no_errors(&result), "is_zero_approx should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_is_zero_approx_return_type_is_bool() {
    let result = infer_str("var _y = is_zero_approx(0.00001)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Bool));
}

// ── Phase 14 misc builtins ────────────────────────────────────────────────────

// ── smoothstep ────────────────────────────────────────────────────────────────

#[test]
fn test_smoothstep_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = smoothstep(0.0, 1.0, 0.5)\n");
    assert!(no_errors(&result), "smoothstep should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_smoothstep_return_type_is_float() {
    let result = infer_str("var _y = smoothstep(0.0, 1.0, 0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── ease ──────────────────────────────────────────────────────────────────────

#[test]
fn test_ease_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = ease(0.5, 2.0)\n");
    assert!(no_errors(&result), "ease should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_ease_return_type_is_float() {
    let result = infer_str("var _y = ease(0.5, 2.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── nearest_po2 ───────────────────────────────────────────────────────────────

#[test]
fn test_nearest_po2_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = nearest_po2(10)\n");
    assert!(no_errors(&result), "nearest_po2 should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_nearest_po2_return_type_is_int() {
    let result = infer_str("var _y = nearest_po2(10)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

// ── hash ──────────────────────────────────────────────────────────────────────

#[test]
fn test_hash_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = hash(42)\n");
    assert!(no_errors(&result), "hash should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_hash_return_type_is_int() {
    let result = infer_str("var _y = hash(42)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

// ── var_to_str ────────────────────────────────────────────────────────────────

#[test]
fn test_var_to_str_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = var_to_str(42)\n");
    assert!(no_errors(&result), "var_to_str should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_var_to_str_return_type_is_string() {
    let result = infer_str("var _y = var_to_str(42)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::GdString));
}

// ── str_to_var ────────────────────────────────────────────────────────────────

#[test]
fn test_str_to_var_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = str_to_var(\"42\")\n");
    assert!(no_errors(&result), "str_to_var should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_str_to_var_return_type_is_variant() {
    let result = infer_str("var _y = str_to_var(\"42\")\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Variant));
}
