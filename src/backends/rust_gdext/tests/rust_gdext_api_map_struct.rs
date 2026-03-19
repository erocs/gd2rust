use super::*;

#[test]
fn test_rust_gdext_api_map_is_constructible() {
    let _am = RustGdextApiMap;
}

#[test]
fn test_rust_gdext_api_map_implements_api_map() {
    // Verify the impl is accessible from the backend module namespace.
    let am = RustGdextApiMap;
    let result = am.map_free_call("print", &[InferredType::GdString]);
    assert!(result.is_some());
}

#[test]
fn test_rust_gdext_api_map_usable_as_box_dyn_api_map() {
    let am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
    let result = am.map_free_call("len", &[InferredType::UntypedArray]);
    assert!(result.is_some());
}

#[test]
fn test_rust_gdext_api_map_usable_as_ref_dyn_api_map() {
    let am = RustGdextApiMap;
    let r: &dyn ApiMap = &am;
    let result = r.map_free_call("print", &[InferredType::Int]);
    assert!(result.is_some());
}

#[test]
fn test_rust_gdext_api_map_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<RustGdextApiMap>();
}

#[test]
fn test_rust_gdext_api_map_is_sync() {
    fn assert_sync<T: Sync>() {}
    assert_sync::<RustGdextApiMap>();
}

#[test]
fn test_rust_gdext_api_map_box_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Box<RustGdextApiMap>>();
}

#[test]
fn test_rust_gdext_api_map_unknown_free_call_returns_none() {
    let am = RustGdextApiMap;
    assert!(am.map_free_call("totally_unknown_gd_func", &[]).is_none());
}

#[test]
fn test_rust_gdext_api_map_unknown_method_call_returns_none() {
    let am = RustGdextApiMap;
    assert!(am.map_method_call(
        &InferredType::Class("Node".into()),
        "take_damage",
        &[InferredType::Int],
    ).is_none());
}

#[test]
fn test_rust_gdext_api_map_spot_check_range_one_arg() {
    let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]);
    assert!(result.is_some());
    let expr = result.unwrap().expression;
    // range(n) → 0..{n}
    assert!(expr.contains(".."), "expected '..' in range expression, got: {expr}");
}

// ── Additional free-call spot checks ─────────────────────────────────────

#[test]
fn test_rust_gdext_api_map_spot_check_printerr() {
    assert!(RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_push_warning() {
    assert!(RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_range_two_args() {
    let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int, InferredType::Int]);
    assert!(result.is_some());
    let expr = result.unwrap().expression;
    assert!(expr.contains(".."), "expected '..' in 2-arg range expression, got: {expr}");
}

#[test]
fn test_rust_gdext_api_map_spot_check_range_three_args() {
    let result = RustGdextApiMap.map_free_call(
        "range",
        &[InferredType::Int, InferredType::Int, InferredType::Int],
    );
    assert!(result.is_some());
    let expr = result.unwrap().expression;
    assert!(
        expr.contains("step_by"),
        "expected 'step_by' in 3-arg range expression, got: {expr}",
    );
}

#[test]
fn test_rust_gdext_api_map_spot_check_abs() {
    assert!(RustGdextApiMap.map_free_call("abs", &[InferredType::Int]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_min() {
    assert!(RustGdextApiMap.map_free_call("min", &[InferredType::Int, InferredType::Int]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_max() {
    assert!(RustGdextApiMap.map_free_call("max", &[InferredType::Int, InferredType::Int]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_clamp() {
    assert!(RustGdextApiMap.map_free_call(
        "clamp",
        &[InferredType::Int, InferredType::Int, InferredType::Int],
    ).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_floor() {
    assert!(RustGdextApiMap.map_free_call("floor", &[InferredType::Float]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_ceil() {
    assert!(RustGdextApiMap.map_free_call("ceil", &[InferredType::Float]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_round() {
    assert!(RustGdextApiMap.map_free_call("round", &[InferredType::Float]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_sqrt() {
    assert!(RustGdextApiMap.map_free_call("sqrt", &[InferredType::Float]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_str_contains_to_string() {
    let result = RustGdextApiMap.map_free_call("str", &[InferredType::Int]);
    assert!(result.is_some());
    let expr = result.unwrap().expression;
    assert!(
        expr.contains("to_string"),
        "expected 'to_string' in str() expression, got: {expr}",
    );
}

#[test]
fn test_rust_gdext_api_map_spot_check_typeof() {
    assert!(RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_is_instance_valid() {
    assert!(RustGdextApiMap.map_free_call(
        "is_instance_valid",
        &[InferredType::Class("Node".into())],
    ).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_deg_to_rad() {
    assert!(RustGdextApiMap.map_free_call("deg_to_rad", &[InferredType::Float]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_rad_to_deg() {
    assert!(RustGdextApiMap.map_free_call("rad_to_deg", &[InferredType::Float]).is_some());
}

#[test]
fn test_rust_gdext_api_map_spot_check_lerp() {
    assert!(RustGdextApiMap.map_free_call(
        "lerp",
        &[InferredType::Float, InferredType::Float, InferredType::Float],
    ).is_some());
}

// ── rand imports ─────────────────────────────────────────────────────────

#[test]
fn test_rust_gdext_api_map_randi_required_imports_contain_rand() {
    let mapped = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    let imports = mapped.required_imports.join(" ");
    assert!(
        imports.contains("rand"),
        "randi required_imports must reference 'rand', got: {imports:?}",
    );
}

#[test]
fn test_rust_gdext_api_map_randf_required_imports_contain_rand() {
    let mapped = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    let imports = mapped.required_imports.join(" ");
    assert!(
        imports.contains("rand"),
        "randf required_imports must reference 'rand', got: {imports:?}",
    );
}

#[test]
fn test_rust_gdext_api_map_randi_range_required_imports_contain_rand() {
    let mapped = RustGdextApiMap
        .map_free_call("randi_range", &[InferredType::Int, InferredType::Int])
        .unwrap();
    let imports = mapped.required_imports.join(" ");
    assert!(
        imports.contains("rand"),
        "randi_range required_imports must reference 'rand', got: {imports:?}",
    );
}
