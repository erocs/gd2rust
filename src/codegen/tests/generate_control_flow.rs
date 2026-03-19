use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Control flow codegen — Phase 2 coverage
//
// The current implementation emits the condition/variable correctly but stubs
// the body as `{ /* ... */ }`. Tests for what IS implemented run normally;
// tests for body emission are #[ignore]d until recursive body generation lands.
// ─────────────────────────────────────────────────────────────────────────────

// ── Passing: condition / keyword emission ─────────────────────────────────────

#[test]
fn test_if_keyword_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc check(x: int):\n    if x > 0:\n        pass\n"
    );
    assert!(
        src.source.contains("if "),
        "expected 'if' keyword in source:\n{}", src.source
    );
}

#[test]
fn test_if_condition_emitted() {
    // The condition expression must appear even when the body is stubbed
    let src = full_pipeline(
        "extends Node\nfunc check(x: int):\n    if x > 0:\n        pass\n"
    );
    assert!(
        src.source.contains("x > 0"),
        "expected condition 'x > 0' in source:\n{}", src.source
    );
}

#[test]
fn test_for_keyword_and_variable_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc loop_ten():\n    for i in range(10):\n        pass\n"
    );
    assert!(
        src.source.contains("for i in"),
        "expected 'for i in' in source:\n{}", src.source
    );
}

#[test]
fn test_while_keyword_and_condition_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc countdown(x: int):\n    while x > 0:\n        pass\n"
    );
    assert!(
        src.source.contains("while x > 0"),
        "expected 'while x > 0' in source:\n{}", src.source
    );
}

#[test]
#[ignore = "elif/else branches are not yet emitted — the current if-stmt codegen only \
            emits the condition and stubs the body; un-ignore when full if/elif/else \
            emission is implemented"]
fn test_if_else_branch_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc classify(x: int):\n    if x > 0:\n        pass\n    else:\n        pass\n"
    );
    assert!(
        src.source.contains("if x > 0"),
        "expected 'if x > 0' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("else"),
        "expected 'else' keyword in source:\n{}", src.source
    );
}

// ── Ignored: body emission (currently stubbed as `{ /* ... */ }`) ─────────────

#[test]
#[ignore = "if/for/while bodies are currently emitted as `{ /* ... */ }` stubs; \
            un-ignore when recursive body generation is implemented"]
fn test_if_body_statements_emitted() {
    let src = full_pipeline(
        "extends Node\nvar health: int\nfunc check():\n    if health <= 0:\n        health = 0\n"
    );
    assert!(
        !src.source.contains("/* ... */"),
        "if body must not be a stub; source:\n{}", src.source
    );
    assert!(
        src.source.contains("health = 0"),
        "expected body statement 'health = 0' in source:\n{}", src.source
    );
}

#[test]
#[ignore = "if/for/while bodies are currently emitted as `{ /* ... */ }` stubs; \
            un-ignore when recursive body generation is implemented"]
fn test_for_loop_body_statements_emitted() {
    let src = full_pipeline(
        "extends Node\nvar total: int\nfunc sum():\n    for i in range(5):\n        total += i\n"
    );
    assert!(
        !src.source.contains("/* ... */"),
        "for loop body must not be a stub; source:\n{}", src.source
    );
    assert!(
        src.source.contains("total += i"),
        "expected body statement 'total += i' in source:\n{}", src.source
    );
}

#[test]
#[ignore = "if/for/while bodies are currently emitted as `{ /* ... */ }` stubs; \
            un-ignore when recursive body generation is implemented"]
fn test_while_loop_body_statements_emitted() {
    let src = full_pipeline(
        "extends Node\nvar count: int\nfunc countdown():\n    while count > 0:\n        count -= 1\n"
    );
    assert!(
        !src.source.contains("/* ... */"),
        "while body must not be a stub; source:\n{}", src.source
    );
    assert!(
        src.source.contains("count -= 1"),
        "expected body statement 'count -= 1' in source:\n{}", src.source
    );
}

#[test]
#[ignore = "if/for/while bodies are currently emitted as `{ /* ... */ }` stubs; \
            un-ignore when recursive body generation is implemented"]
fn test_nested_if_in_for_emitted() {
    let src = full_pipeline(
        "extends Node\nvar count: int\nfunc count_pos():\n    for i in range(10):\n        if i > 0:\n            count += 1\n"
    );
    assert!(
        !src.source.contains("/* ... */"),
        "nested control flow bodies must not be stubs; source:\n{}", src.source
    );
    assert!(
        src.source.contains("count += 1"),
        "expected nested body statement 'count += 1' in source:\n{}", src.source
    );
}

// ── Ignored: fn init() generation ────────────────────────────────────────────

#[test]
#[ignore = "fn init() with default-value assignments is not yet implemented (Phase 2 deliverable); \
            un-ignore when init generation is complete"]
fn test_init_function_generated_for_class_with_exported_fields() {
    // When a class has @export fields with default values, an init() function
    // should be generated that assigns those defaults.
    let src = full_pipeline(
        "class_name Player\nextends CharacterBody2D\n\
         @export var speed: float = 200.0\n\
         @export var health: int = 100\n"
    );
    assert!(
        src.source.contains("fn init("),
        "expected 'fn init(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("200") || src.source.contains("speed"),
        "expected default value assignment in init; source:\n{}", src.source
    );
}
