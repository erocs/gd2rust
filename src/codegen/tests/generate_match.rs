use super::*;

// Helper: a simple one-armed match in a function body.
fn simple_match_src() -> GeneratedSource {
    full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        0:\n            pass\n        _:\n            pass\n"
    )
}

#[test]
fn test_match_emits_rust_match_keyword() {
    let src = simple_match_src();
    assert!(
        src.source.contains("match x"),
        "expected 'match x' in source:\n{}", src.source
    );
}

#[test]
fn test_match_no_todo_comment() {
    // The TODO stub must be gone after Phase 3 implementation.
    let src = simple_match_src();
    assert!(
        !src.source.contains("// TODO: match"),
        "expected no '// TODO: match' stub in source:\n{}", src.source
    );
}

#[test]
fn test_match_wildcard_arm() {
    let src = simple_match_src();
    assert!(
        src.source.contains("_ =>"),
        "expected '_ =>' wildcard arm in source:\n{}", src.source
    );
}

#[test]
fn test_match_literal_integer_arm() {
    let src = simple_match_src();
    assert!(
        src.source.contains("0 =>"),
        "expected '0 =>' literal arm in source:\n{}", src.source
    );
}

#[test]
fn test_match_literal_string_arm() {
    let src = full_pipeline(
        "extends Node\nfunc check(s: String) -> void:\n    match s:\n        \"idle\":\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("\"idle\" =>"),
        "expected '\"idle\" =>' literal string arm in source:\n{}", src.source
    );
}

#[test]
fn test_match_enum_variant_arm() {
    // State.IDLE in GDScript becomes State::IDLE in Rust.
    let src = full_pipeline(
        "extends Node\nenum State { IDLE, RUNNING }\nfunc check(s: int) -> void:\n    match s:\n        State.IDLE:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("State::IDLE") || src.source.contains("State::Idle"),
        "expected 'State::IDLE' (or PascalCase) enum variant arm in source:\n{}", src.source
    );
}

#[test]
fn test_match_binding_arm() {
    // `var n:` in a match arm is a binding pattern — emits `n =>` in Rust.
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        var n:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("n =>"),
        "expected 'n =>' binding arm in source:\n{}", src.source
    );
}

#[test]
fn test_match_alternative_arm() {
    // `1, 2:` in GDScript becomes `1 | 2 =>` in Rust.
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        1, 2:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("1 | 2 =>") || src.source.contains("1 |2 =>"),
        "expected '1 | 2 =>' alternative arm in source:\n{}", src.source
    );
}

#[test]
fn test_match_multiple_arms_all_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        0:\n            pass\n        1:\n            pass\n        _:\n            pass\n"
    );
    assert!(src.source.contains("0 =>"), "expected '0 =>' arm:\n{}", src.source);
    assert!(src.source.contains("1 =>"), "expected '1 =>' arm:\n{}", src.source);
    assert!(src.source.contains("_ =>"), "expected '_ =>' arm:\n{}", src.source);
}

#[test]
fn test_match_body_statements_emitted() {
    // An arm body with a real statement must not produce an empty arm.
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        0:\n            print(x)\n        _:\n            pass\n"
    );
    // The 0 arm must have a non-empty body (contains the print call result).
    // We check that the 0 arm is NOT just `0 => {}`.
    let source = &src.source;
    if let Some(zero_arm_pos) = source.find("0 =>") {
        let after_arm = &source[zero_arm_pos..];
        let arm_end = after_arm.find(|c| c == '}').unwrap_or(after_arm.len());
        let arm_body = &after_arm[..arm_end + 1];
        assert!(
            arm_body.len() > "0 => {}".len(),
            "expected non-empty arm body for 0 arm; got: {arm_body}"
        );
    } else {
        panic!("'0 =>' arm not found in source:\n{source}");
    }
}

#[test]
fn test_match_in_function_body() {
    // The match statement must appear inside the function's code block.
    let src = full_pipeline(
        "extends Node\nfunc do_match(x: int) -> void:\n    match x:\n        0:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("fn do_match("),
        "expected 'fn do_match(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("match x"),
        "expected 'match x' inside fn do_match body:\n{}", src.source
    );
}

// ── Phase 17: Negative literal match patterns ─────────────────────────────────

#[test]
fn test_negative_int_match_pattern_emits_negative_literal() {
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        -1:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("-1 =>"),
        "expected '-1 =>' for negative int match pattern:\n{}", src.source
    );
}

#[test]
fn test_negative_int_match_pattern_no_unsupported_construct() {
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        -1:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        !src.source.contains("complex literal match pattern"),
        "negative int match should not emit UnsupportedConstruct message:\n{}", src.source
    );
}

#[test]
fn test_negative_float_match_pattern_emits_negative_literal() {
    let src = full_pipeline(
        "extends Node\nfunc check(x: float) -> void:\n    match x:\n        -1.5:\n            pass\n        _:\n            pass\n"
    );
    assert!(
        src.source.contains("-1.5 =>") || src.source.contains("-1.5_f"),
        "expected '-1.5' for negative float match pattern:\n{}", src.source
    );
}

#[test]
fn test_negative_match_pattern_not_wildcard() {
    // Must emit the actual value, not fall through to wildcard _
    let src = full_pipeline(
        "extends Node\nfunc check(x: int) -> void:\n    match x:\n        -42:\n            pass\n        _:\n            pass\n"
    );
    // Count occurrences: we expect "-42 =>" not just more "_"
    assert!(
        src.source.contains("-42"),
        "expected '-42' literal in match arm (not wildcard):\n{}", src.source
    );
}
