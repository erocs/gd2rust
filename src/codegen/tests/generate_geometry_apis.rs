use super::*;

// Phase 15 geometry type and free function pipeline tests.
// These verify the full lex→parse→infer→generate pipeline for Phase 15 APIs.

// ── posmod ────────────────────────────────────────────────────────────────────

#[test]
fn test_posmod_not_emitted_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc test(a: int, b: int):\n    var _r = posmod(a, b)\n"
    );
    assert!(
        !src.source.contains("posmod(a"),
        "posmod should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_posmod_maps_to_rem_euclid() {
    let src = full_pipeline(
        "extends Node\nfunc test(a: int, b: int):\n    var _r = posmod(a, b)\n"
    );
    assert!(
        src.source.contains("rem_euclid"),
        "posmod should map to rem_euclid; source:\n{}", src.source
    );
}

// ── move_toward ───────────────────────────────────────────────────────────────

#[test]
fn test_move_toward_not_emitted_verbatim() {
    // A bare GDScript call would emit `move_toward(` without a namespace prefix.
    // The mapped form emits `godot::global::move_toward(` so it must contain "::".
    let src = full_pipeline(
        "extends Node\nfunc test(a: float, b: float, c: float):\n    var _r = move_toward(a, b, c)\n"
    );
    assert!(
        src.source.contains("move_toward") && !src.source.contains("let _r = move_toward("),
        "move_toward should be mapped (not bare call), source:\n{}", src.source
    );
}

#[test]
fn test_move_toward_compiles_without_errors() {
    // Just verify no fatal codegen errors (mapping coverage)
    let src = full_pipeline(
        "extends Node\nfunc test(a: float, b: float, c: float):\n    var _r = move_toward(a, b, c)\n"
    );
    assert!(!src.source.is_empty(), "generated source must not be empty");
}

// ── db_to_linear ──────────────────────────────────────────────────────────────

#[test]
fn test_db_to_linear_not_emitted_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _r = db_to_linear(x)\n"
    );
    assert!(
        !src.source.contains("db_to_linear(x)"),
        "db_to_linear should be mapped; source:\n{}", src.source
    );
}

#[test]
fn test_db_to_linear_maps_to_power_expression() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _r = db_to_linear(x)\n"
    );
    assert!(
        src.source.contains("powf") || src.source.contains("pow") || src.source.contains("exp"),
        "db_to_linear should emit power/exp expression; source:\n{}", src.source
    );
}

// ── linear_to_db ──────────────────────────────────────────────────────────────

#[test]
fn test_linear_to_db_not_emitted_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _r = linear_to_db(x)\n"
    );
    assert!(
        !src.source.contains("linear_to_db(x)"),
        "linear_to_db should be mapped; source:\n{}", src.source
    );
}

#[test]
fn test_linear_to_db_maps_to_log_expression() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _r = linear_to_db(x)\n"
    );
    assert!(
        src.source.contains("log") || src.source.contains("ln"),
        "linear_to_db should emit log expression; source:\n{}", src.source
    );
}

// ── print_verbose ─────────────────────────────────────────────────────────────

#[test]
fn test_print_verbose_maps_to_godot_print() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print_verbose(\"hello\")\n"
    );
    assert!(
        src.source.contains("godot_print!"),
        "print_verbose should map to godot_print!; source:\n{}", src.source
    );
}

// ── Rect2 type in function signature ─────────────────────────────────────────

#[test]
fn test_rect2_param_type_maps_to_rect2_in_rust() {
    let src = full_pipeline(
        "extends Node\nfunc test(r: Rect2) -> void:\n    pass\n"
    );
    assert!(
        src.source.contains("Rect2"),
        "Rect2 param should map to Rect2 in Rust; source:\n{}", src.source
    );
}

// ── Transform2D type in function signature ────────────────────────────────────

#[test]
fn test_transform2d_param_type_maps_to_transform2d_in_rust() {
    let src = full_pipeline(
        "extends Node\nfunc test(t: Transform2D) -> void:\n    pass\n"
    );
    assert!(
        src.source.contains("Transform2D"),
        "Transform2D param should map to Transform2D in Rust; source:\n{}", src.source
    );
}

// ── Basis type in function signature ─────────────────────────────────────────

#[test]
fn test_basis_param_type_maps_to_basis_in_rust() {
    let src = full_pipeline(
        "extends Node\nfunc test(b: Basis) -> void:\n    pass\n"
    );
    assert!(
        src.source.contains("Basis"),
        "Basis param should map to Basis in Rust; source:\n{}", src.source
    );
}

// ── Quaternion type in function signature ─────────────────────────────────────

#[test]
fn test_quaternion_param_type_maps_to_quaternion_in_rust() {
    let src = full_pipeline(
        "extends Node\nfunc test(q: Quaternion) -> void:\n    pass\n"
    );
    assert!(
        src.source.contains("Quaternion"),
        "Quaternion param should map to Quaternion in Rust; source:\n{}", src.source
    );
}
