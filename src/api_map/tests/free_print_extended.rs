use super::*;

// ── print_rich ───────────────────────────────────────────────────────────────

#[test]
fn test_print_rich_no_args_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print_rich", &[]).is_some());
}

#[test]
fn test_print_rich_one_arg_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print_rich", &[InferredType::GdString]).is_some());
}

#[test]
fn test_print_rich_maps_to_godot_print_macro() {
    let r = RustGdextApiMap.map_free_call("print_rich", &[InferredType::GdString]).unwrap();
    assert!(
        r.expression.contains("godot_print!"),
        "expected 'godot_print!' in: {:?}", r.expression
    );
}

#[test]
fn test_print_rich_multi_arg_maps_to_godot_print_macro() {
    let r = RustGdextApiMap.map_free_call(
        "print_rich",
        &[InferredType::GdString, InferredType::Int],
    ).unwrap();
    assert!(
        r.expression.contains("godot_print!"),
        "expected 'godot_print!' in: {:?}", r.expression
    );
}

// ── print_debug ──────────────────────────────────────────────────────────────

#[test]
fn test_print_debug_no_args_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print_debug", &[]).is_some());
}

#[test]
fn test_print_debug_one_arg_returns_some() {
    assert!(RustGdextApiMap.map_free_call("print_debug", &[InferredType::GdString]).is_some());
}

#[test]
fn test_print_debug_maps_to_godot_print_macro() {
    let r = RustGdextApiMap.map_free_call("print_debug", &[InferredType::GdString]).unwrap();
    assert!(
        r.expression.contains("godot_print!"),
        "expected 'godot_print!' in: {:?}", r.expression
    );
}

// ── get_stack → unsupported comment ─────────────────────────────────────────

#[test]
fn test_get_stack_returns_some() {
    // get_stack() has no gdext equivalent — must return Some with a comment expression
    assert!(RustGdextApiMap.map_free_call("get_stack", &[]).is_some());
}

#[test]
fn test_get_stack_expression_is_comment() {
    let r = RustGdextApiMap.map_free_call("get_stack", &[]).unwrap();
    assert!(
        r.expression.contains("//") || r.expression.contains("/*"),
        "expected a comment expression for get_stack, got: {:?}", r.expression
    );
}

// ── inst_to_dict → unsupported comment ──────────────────────────────────────

#[test]
fn test_inst_to_dict_returns_some() {
    assert!(RustGdextApiMap.map_free_call("inst_to_dict", &[InferredType::Variant]).is_some());
}

#[test]
fn test_inst_to_dict_expression_is_comment() {
    let r = RustGdextApiMap.map_free_call("inst_to_dict", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("//") || r.expression.contains("/*"),
        "expected a comment expression for inst_to_dict, got: {:?}", r.expression
    );
}

// ── dict_to_inst → unsupported comment ──────────────────────────────────────

#[test]
fn test_dict_to_inst_returns_some() {
    assert!(RustGdextApiMap.map_free_call("dict_to_inst", &[InferredType::Dictionary]).is_some());
}

#[test]
fn test_dict_to_inst_expression_is_comment() {
    let r = RustGdextApiMap.map_free_call("dict_to_inst", &[InferredType::Dictionary]).unwrap();
    assert!(
        r.expression.contains("//") || r.expression.contains("/*"),
        "expected a comment expression for dict_to_inst, got: {:?}", r.expression
    );
}
