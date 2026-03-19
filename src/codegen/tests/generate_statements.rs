use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Statement codegen — Phase 2 coverage
//
// Verifies that individual statement kinds (var decl, assign, augmented assign,
// return, break, continue) are correctly emitted in method bodies.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_var_declaration_with_initializer_emitted() {
    // `var x: int = 5` in a method body must emit `let x = 5`
    let src = full_pipeline(
        "extends Node\nfunc setup():\n    var x: int = 5\n"
    );
    assert!(
        src.source.contains("let x"),
        "expected 'let x' for var declaration in source:\n{}", src.source
    );
    assert!(
        src.source.contains("= 5"),
        "expected initializer '= 5' in source:\n{}", src.source
    );
}

#[test]
fn test_var_declaration_without_initializer_emitted() {
    // `var x: int` without a default must still emit `let x`
    let src = full_pipeline(
        "extends Node\nfunc setup():\n    var x: int\n"
    );
    assert!(
        src.source.contains("let x"),
        "expected 'let x' for uninitialized var declaration in source:\n{}", src.source
    );
}

#[test]
fn test_simple_assignment_emitted() {
    // `x = 10` in a method body must emit `x = 10`
    let src = full_pipeline(
        "extends Node\nvar x: int\nfunc update():\n    x = 10\n"
    );
    assert!(
        src.source.contains("x = 10"),
        "expected 'x = 10' assignment in source:\n{}", src.source
    );
}

#[test]
fn test_augmented_assignment_sub_emitted() {
    // `health -= amount` in GDScript must become `health -= amount` in Rust
    let src = full_pipeline(
        "extends Node\nvar health: int\nfunc take_damage(amount: int):\n    health -= amount\n"
    );
    assert!(
        src.source.contains("health -= amount"),
        "expected 'health -= amount' in source:\n{}", src.source
    );
}

#[test]
fn test_augmented_assignment_add_emitted() {
    let src = full_pipeline(
        "extends Node\nvar score: int\nfunc add_score(n: int):\n    score += n\n"
    );
    assert!(
        src.source.contains("score += n"),
        "expected 'score += n' in source:\n{}", src.source
    );
}

#[test]
fn test_augmented_assignment_mul_emitted() {
    let src = full_pipeline(
        "extends Node\nvar speed: float\nfunc double_speed():\n    speed *= 2.0\n"
    );
    assert!(
        src.source.contains("speed *= 2"),
        "expected 'speed *= 2...' in source:\n{}", src.source
    );
}

#[test]
fn test_return_with_value_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc get_health() -> int:\n    return 100\n"
    );
    assert!(
        src.source.contains("return 100"),
        "expected 'return 100' in source:\n{}", src.source
    );
}

#[test]
fn test_return_without_value_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc early_exit():\n    return\n"
    );
    assert!(
        src.source.contains("return"),
        "expected 'return' in source:\n{}", src.source
    );
}

#[test]
#[ignore = "break/continue are only valid inside loop bodies, which are currently \
            emitted as `{ /* ... */ }` stubs; un-ignore when recursive body generation is implemented"]
fn test_break_statement_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc find_first():\n    for i in range(10):\n        break\n"
    );
    assert!(
        src.source.contains("break"),
        "expected 'break' statement in source:\n{}", src.source
    );
}

#[test]
#[ignore = "break/continue are only valid inside loop bodies, which are currently \
            emitted as `{ /* ... */ }` stubs; un-ignore when recursive body generation is implemented"]
fn test_continue_statement_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc skip_odds():\n    for i in range(10):\n        continue\n"
    );
    assert!(
        src.source.contains("continue"),
        "expected 'continue' statement in source:\n{}", src.source
    );
}
