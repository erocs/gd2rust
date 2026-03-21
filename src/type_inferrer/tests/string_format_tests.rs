use super::*;

// ── string_format_tests.rs — Phase 6 ─────────────────────────────────────────
//
// When `BinOp::Mod` has a GdString LHS, the inferred result type must be
// GdString (not Int), because `"fmt %s" % val` is a string format operation.
//
// Integer modulo is unchanged: `n % m` where n: int → Int.
// ─────────────────────────────────────────────────────────────────────────────

// ── GdString % x → GdString ──────────────────────────────────────────────────

#[test]
fn test_string_format_single_arg_infers_gdstring() {
    // `var msg := "Hello %s" % name` → InferredType::GdString
    let result = infer_str("var name: String\nvar msg := \"Hello %s\" % name\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::GdString),
        "expected GdString for string % val; got {:?}", v.inferred_type
    );
}

#[test]
fn test_string_format_int_arg_infers_gdstring() {
    // `var s := "Count: %d" % n` where n: int → GdString (not Int)
    let result = infer_str("var n: int\nvar s := \"Count: %d\" % n\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::GdString),
        "expected GdString for string % int; got {:?}", v.inferred_type
    );
}

#[test]
fn test_string_format_array_arg_infers_gdstring() {
    // `var s := "a: %s, b: %d" % [x, y]` → GdString
    let result = infer_str(
        "var x: String\nvar y: int\nvar s := \"a: %s, b: %d\" % [x, y]\n"
    );
    let v = result.file.items[2].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::GdString),
        "expected GdString for string % array; got {:?}", v.inferred_type
    );
}

#[test]
fn test_string_format_expr_node_inferred_type_is_gdstring() {
    // Contract: the BinOp Expr node itself (not just the var) carries GdString.
    let result = infer_str("var name: String\nvar msg := \"Hi %s\" % name\n");
    let v = result.file.items[1].as_class_var().unwrap();
    let expr = v.default_value.as_ref().expect("expected initializer");
    assert_eq!(
        expr.inferred_type,
        Some(InferredType::GdString),
        "BinOp(Mod, GdString LHS) expr node must carry GdString; got {:?}", expr.inferred_type
    );
}

// ── int % int stays Int (regression guard) ────────────────────────────────────

#[test]
fn test_int_modulo_int_still_infers_int() {
    // Plain integer modulo must NOT be affected by the string-format rule.
    let result = infer_str("var n: int\nvar r := n % 3\n");
    let v = result.file.items[1].as_class_var().unwrap();
    assert_eq!(
        v.inferred_type,
        Some(InferredType::Int),
        "int % int must still infer Int, not GdString; got {:?}", v.inferred_type
    );
}
