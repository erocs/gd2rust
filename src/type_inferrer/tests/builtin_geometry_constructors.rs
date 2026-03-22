use super::*;

// Phase 15: TypeInferrer recognition of new free functions and geometry
// type constructors. These tests FAIL until Phase 15 adds the missing
// entries to is_builtin() / builtin_ret() in type_inferrer/mod.rs.

// ── posmod ────────────────────────────────────────────────────────────────────

#[test]
fn test_posmod_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = posmod(7, 3)\n");
    assert!(no_errors(&result), "posmod should be a builtin, errors: {:?}", result.diagnostics);
}

#[test]
fn test_posmod_return_type_is_int() {
    let result = infer_str("var _y = posmod(7, 3)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Int));
}

// ── move_toward ───────────────────────────────────────────────────────────────

#[test]
fn test_move_toward_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = move_toward(0.0, 1.0, 0.1)\n");
    assert!(
        no_errors(&result),
        "move_toward should be a builtin, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_move_toward_return_type_is_float() {
    let result = infer_str("var _y = move_toward(0.0, 1.0, 0.1)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── pingpong ──────────────────────────────────────────────────────────────────

#[test]
fn test_pingpong_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = pingpong(3.5, 2.0)\n");
    assert!(
        no_errors(&result),
        "pingpong should be a builtin, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_pingpong_return_type_is_float() {
    let result = infer_str("var _y = pingpong(3.5, 2.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── cubic_interpolate ─────────────────────────────────────────────────────────

#[test]
fn test_cubic_interpolate_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = cubic_interpolate(0.0, 1.0, 0.0, 1.0, 0.5)\n");
    assert!(
        no_errors(&result),
        "cubic_interpolate should be a builtin, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_cubic_interpolate_return_type_is_float() {
    let result = infer_str("var _y = cubic_interpolate(0.0, 1.0, 0.0, 1.0, 0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── db_to_linear ──────────────────────────────────────────────────────────────

#[test]
fn test_db_to_linear_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = db_to_linear(-6.0)\n");
    assert!(
        no_errors(&result),
        "db_to_linear should be a builtin, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_db_to_linear_return_type_is_float() {
    let result = infer_str("var _y = db_to_linear(-6.0)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── linear_to_db ──────────────────────────────────────────────────────────────

#[test]
fn test_linear_to_db_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = linear_to_db(0.5)\n");
    assert!(
        no_errors(&result),
        "linear_to_db should be a builtin, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_linear_to_db_return_type_is_float() {
    let result = infer_str("var _y = linear_to_db(0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── print_verbose ─────────────────────────────────────────────────────────────

#[test]
fn test_print_verbose_recognized_as_builtin_no_error() {
    let result = infer_str("extends Node\nfunc _ready():\n    print_verbose(\"hello\")\n");
    assert!(
        no_errors(&result),
        "print_verbose should be a builtin, errors: {:?}", result.diagnostics
    );
}

// ── bezier_interpolate ────────────────────────────────────────────────────────

#[test]
fn test_bezier_interpolate_recognized_as_builtin_no_error() {
    let result = infer_str("var _y = bezier_interpolate(0.0, 1.0, 0.0, 1.0, 0.5)\n");
    assert!(
        no_errors(&result),
        "bezier_interpolate should be a builtin, errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_bezier_interpolate_return_type_is_float() {
    let result = infer_str("var _y = bezier_interpolate(0.0, 1.0, 0.0, 1.0, 0.5)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Float));
}

// ── Rect2 constructor return type ─────────────────────────────────────────────

#[test]
fn test_rect2_constructor_returns_rect2_type() {
    let result = infer_str("var _r = Rect2(0, 0, 100, 100)\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type, Some(InferredType::Rect2),
        "Rect2(...) constructor should infer as Rect2"
    );
}

// ── Transform2D constructor return type ───────────────────────────────────────

#[test]
fn test_transform2d_constructor_no_error() {
    let result = infer_str("var _t: Transform2D = Transform2D()\n");
    assert!(
        no_errors(&result),
        "Transform2D type hint should be recognised, errors: {:?}", result.diagnostics
    );
}

// ── Basis constructor return type ─────────────────────────────────────────────

#[test]
fn test_basis_type_hint_recognised() {
    let result = infer_str("var _b: Basis = Basis()\n");
    assert!(
        no_errors(&result),
        "Basis type hint should be recognised, errors: {:?}", result.diagnostics
    );
}

// ── Quaternion constructor return type ────────────────────────────────────────

#[test]
fn test_quaternion_type_hint_recognised() {
    let result = infer_str("var _q: Quaternion = Quaternion()\n");
    assert!(
        no_errors(&result),
        "Quaternion type hint should be recognised, errors: {:?}", result.diagnostics
    );
}

// ── Plane type hint recognised ────────────────────────────────────────────────

#[test]
fn test_plane_type_hint_recognised() {
    let result = infer_str("var _p: Plane = Plane()\n");
    assert!(
        no_errors(&result),
        "Plane type hint should be recognised, errors: {:?}", result.diagnostics
    );
}

// ── AABB type hint recognised ─────────────────────────────────────────────────

#[test]
fn test_aabb_type_hint_recognised() {
    let result = infer_str("var _a: AABB = AABB()\n");
    assert!(
        no_errors(&result),
        "AABB type hint should be recognised, errors: {:?}", result.diagnostics
    );
}
