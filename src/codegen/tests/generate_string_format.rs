use super::*;

// ── generate_string_format.rs — Phase 6 ──────────────────────────────────────
//
// GDScript's `"fmt %s" % val` and `"fmt" % [a, b]` are parsed today as
// BinOp(StringLit, Mod, rhs).  When codegen detects that the LHS inferred
// type is GdString it must emit Rust `format!("fmt {}", val)` instead of
// `fmt % val`.
//
// Specifier mapping:  %s → {}   %d → {}   %f → {}   %v → {}
// Array RHS:          `"a: %s, b: %d" % [a, b]` → `format!("a: {}, b: {}", a, b)`
// Int % Int guard:    `n % 3` where n: int must NOT use format!
// ─────────────────────────────────────────────────────────────────────────────

// ── %s specifier ─────────────────────────────────────────────────────────────

#[test]
fn test_string_format_s_emits_format_macro() {
    let src = full_pipeline(
        "extends Node\nfunc greet(name: String):\n    var msg := \"Hello %s\" % name\n"
    );
    assert!(
        src.source.contains("format!("),
        "expected format!( in source:\n{}", src.source
    );
}

#[test]
fn test_string_format_s_specifier_replaced_with_braces() {
    let src = full_pipeline(
        "extends Node\nfunc greet(name: String):\n    var msg := \"Hello %s\" % name\n"
    );
    assert!(
        src.source.contains("Hello {}"),
        "expected 'Hello {{}}' placeholder in source:\n{}", src.source
    );
}

#[test]
fn test_string_format_s_does_not_emit_percent_op() {
    let src = full_pipeline(
        "extends Node\nfunc greet(name: String):\n    var msg := \"Hello %s\" % name\n"
    );
    assert!(
        !src.source.contains("\"Hello %s\" %"),
        "must not emit raw % operator for string format:\n{}", src.source
    );
}

// ── %d specifier ─────────────────────────────────────────────────────────────

#[test]
fn test_string_format_d_emits_format_macro() {
    let src = full_pipeline(
        "extends Node\nfunc show_count(n: int):\n    var msg := \"Count: %d\" % n\n"
    );
    assert!(
        src.source.contains("format!("),
        "expected format!( for %d; source:\n{}", src.source
    );
    assert!(
        src.source.contains("Count: {}"),
        "expected 'Count: {{}}' placeholder; source:\n{}", src.source
    );
}

// ── %f specifier ─────────────────────────────────────────────────────────────

#[test]
fn test_string_format_f_emits_format_macro() {
    let src = full_pipeline(
        "extends Node\nfunc show_ratio(r: float):\n    var msg := \"Ratio: %f\" % r\n"
    );
    assert!(
        src.source.contains("format!("),
        "expected format!( for %f; source:\n{}", src.source
    );
    assert!(
        src.source.contains("Ratio: {}"),
        "expected 'Ratio: {{}}' placeholder; source:\n{}", src.source
    );
}

// ── %v specifier ─────────────────────────────────────────────────────────────

#[test]
fn test_string_format_v_emits_format_macro() {
    let src = full_pipeline(
        "extends Node\nfunc show_val(v: int):\n    var msg := \"Val: %v\" % v\n"
    );
    assert!(
        src.source.contains("format!("),
        "expected format!( for %v; source:\n{}", src.source
    );
}

// ── array RHS ────────────────────────────────────────────────────────────────

#[test]
fn test_string_format_array_rhs_emits_format_with_all_args() {
    // `"a: %s, b: %d" % [x, y]` → `format!("a: {}, b: {}", x, y)`
    let src = full_pipeline(
        "extends Node\nfunc describe(x: String, y: int):\n    var msg := \"a: %s, b: %d\" % [x, y]\n"
    );
    assert!(
        src.source.contains("format!("),
        "expected format!( for array rhs; source:\n{}", src.source
    );
    // Both args must appear as separate format arguments
    assert!(
        src.source.contains("a: {}, b: {}"),
        "expected both placeholders replaced; source:\n{}", src.source
    );
}

// ── integer % integer is NOT format! ─────────────────────────────────────────

#[test]
fn test_int_modulo_int_does_not_emit_format_macro() {
    let src = full_pipeline(
        "extends Node\nfunc wrap(n: int) -> int:\n    return n % 10\n"
    );
    assert!(
        !src.source.contains("format!("),
        "int % int must NOT emit format!(; source:\n{}", src.source
    );
    assert!(
        src.source.contains("% 10") || src.source.contains("%10"),
        "expected modulo operator in source:\n{}", src.source
    );
}

// ── result type does not emit TODO ────────────────────────────────────────────

#[test]
fn test_string_format_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc greet(name: String):\n    var msg := \"Hi %s\" % name\n"
    );
    assert!(
        !src.source.contains("TODO"),
        "string format must not emit TODO; source:\n{}", src.source
    );
}

// ── multi-specifier single string ─────────────────────────────────────────────

#[test]
fn test_string_format_multiple_specifiers_in_template() {
    // `"x=%d y=%d" % [x, y]` — two specifiers both replaced
    let src = full_pipeline(
        "extends Node\nfunc coords(x: int, y: int):\n    var s := \"x=%d y=%d\" % [x, y]\n"
    );
    assert!(
        src.source.contains("format!("),
        "expected format!( for multi-specifier; source:\n{}", src.source
    );
    assert!(
        src.source.contains("x={} y={}"),
        "expected both %d replaced with {{}}; source:\n{}", src.source
    );
}
