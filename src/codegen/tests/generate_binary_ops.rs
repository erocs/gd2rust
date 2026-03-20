use super::*;

// ── Pow ────────────────────────────────────────────────────────────────────────

#[test]
fn test_pow_int_int_uses_pow_method() {
    let src = full_pipeline(
        "extends Node\nfunc calc() -> int:\n    return 2 ** 3\n"
    );
    assert!(
        src.source.contains(".pow(") || src.source.contains("powf("),
        "expected .pow( or powf( in source:\n{}", src.source
    );
}

#[test]
fn test_pow_float_float_uses_powf() {
    let src = full_pipeline(
        "extends Node\nfunc calc() -> float:\n    return 2.0 ** 3.0\n"
    );
    assert!(
        src.source.contains("powf("),
        "expected powf( in source:\n{}", src.source
    );
}

#[test]
fn test_pow_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc calc() -> float:\n    return 2.0 ** 3.0\n"
    );
    assert!(
        !src.source.contains("TODO: unsupported binary op"),
        "expected no TODO in source:\n{}", src.source
    );
}

// ── In ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_in_operator_emits_contains() {
    let src = full_pipeline(
        "extends Node\nfunc check(arr: Array) -> bool:\n    return 5 in arr\n"
    );
    assert!(
        src.source.contains("contains"),
        "expected 'contains' in source:\n{}", src.source
    );
}

#[test]
fn test_in_operator_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc check(arr: Array) -> bool:\n    return 5 in arr\n"
    );
    assert!(
        !src.source.contains("TODO: unsupported binary op"),
        "expected no TODO in source:\n{}", src.source
    );
}

// ── NotIn ──────────────────────────────────────────────────────────────────────

#[test]
fn test_not_in_operator_emits_not_contains() {
    let src = full_pipeline(
        "extends Node\nfunc check(arr: Array) -> bool:\n    return 5 not in arr\n"
    );
    assert!(
        src.source.contains("contains"),
        "expected 'contains' in source:\n{}", src.source
    );
    assert!(
        src.source.contains('!'),
        "expected '!' for 'not in' in source:\n{}", src.source
    );
}

// ── Is ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_is_operator_emits_is_instance_of() {
    let src = full_pipeline(
        "extends Node\nfunc check(n: Node) -> bool:\n    return n is Node\n"
    );
    assert!(
        src.source.contains("is_instance_of"),
        "expected 'is_instance_of' in source:\n{}", src.source
    );
}

#[test]
fn test_is_operator_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc check(n: Node) -> bool:\n    return n is Node\n"
    );
    assert!(
        !src.source.contains("TODO: unsupported binary op"),
        "expected no TODO in source:\n{}", src.source
    );
}

// ── IsNot ──────────────────────────────────────────────────────────────────────

#[test]
fn test_is_not_operator_emits_negated_is_instance_of() {
    let src = full_pipeline(
        "extends Node\nfunc check(n: Node) -> bool:\n    return n is not Node\n"
    );
    assert!(
        src.source.contains("is_instance_of"),
        "expected 'is_instance_of' in source:\n{}", src.source
    );
    assert!(
        src.source.contains('!'),
        "expected '!' for 'is not' in source:\n{}", src.source
    );
}

// ── As ─────────────────────────────────────────────────────────────────────────

#[test]
fn test_as_operator_int_to_float_emits_cast() {
    let src = full_pipeline(
        "extends Node\nfunc calc(x: int) -> float:\n    return x as float\n"
    );
    assert!(
        src.source.contains("as f64") || src.source.contains("as i64"),
        "expected cast in source:\n{}", src.source
    );
}

#[test]
fn test_as_operator_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc calc(x: int) -> float:\n    return x as float\n"
    );
    assert!(
        !src.source.contains("TODO: unsupported binary op"),
        "expected no TODO in source:\n{}", src.source
    );
}
