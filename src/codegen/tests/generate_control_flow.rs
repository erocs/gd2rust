use super::*;

// ─────────────────────────────────────────────────────────────────────────────
//
// is complete: conditions, bodies, elif/else chains, nested control
// flow, fn init(), and multi-statement bodies are all fully generated.
// All tests in this file run without #[ignore].
// ─────────────────────────────────────────────────────────────────────────────

// ── Condition / keyword emission ──────────────────────────────────────────────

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
fn test_for_over_range_does_not_use_iter_shared() {
    // range() returns an int sequence — no .iter_shared() needed
    let src = full_pipeline(
        "extends Node\nfunc loop_ten():\n    for i in range(10):\n        pass\n"
    );
    assert!(
        !src.source.contains("iter_shared"),
        "unexpected 'iter_shared' for range() loop in source:\n{}", src.source
    );
}

#[test]
fn test_for_over_typed_array_uses_iter_shared() {
    // Array[Node] iterable → codegen appends .iter_shared()
    let src = full_pipeline(
        "extends Node\nfunc visit(items: Array[Node]):\n    for child in items:\n        pass\n"
    );
    assert!(
        src.source.contains("iter_shared"),
        "expected 'iter_shared' for typed-array loop in source:\n{}", src.source
    );
}

#[test]
fn test_for_over_get_children_uses_iter_shared() {
    // get_children() returns typedarray::Node → codegen appends .iter_shared()
    let src = full_pipeline(
        "extends Node\nfunc visit_all():\n    for child in get_children():\n        pass\n"
    );
    assert!(
        src.source.contains("iter_shared"),
        "expected 'iter_shared' for get_children() loop in source:\n{}", src.source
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

// ── Body emission ─────────────────────────────────────────────────────────────

#[test]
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

// ── fn init() generation ─────────────────────────────────────────────────────

#[test]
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

// ── elif / else-if chains ─────────────────────────────────────────────────────

#[test]
fn test_elif_branch_condition_and_body_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc classify(x: int):\n    if x > 0:\n        pass\n    elif x < 0:\n        pass\n"
    );
    assert!(
        src.source.contains("else if x < 0"),
        "expected 'else if x < 0' for elif branch; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("/* ... */"),
        "elif body must not be a stub; source:\n{}", src.source
    );
}

#[test]
fn test_elif_else_chain_all_branches_emitted() {
    let src = full_pipeline(
        "extends Node\nvar x: int\nfunc classify():\n    if x > 0:\n        x = 1\n    elif x < 0:\n        x = -1\n    else:\n        x = 0\n"
    );
    // class field `x` → `self.x` in method bodies
    assert!(src.source.contains("if self.x > 0"), "expected 'if self.x > 0'; source:\n{}", src.source);
    assert!(src.source.contains("else if self.x < 0"), "expected 'else if self.x < 0'; source:\n{}", src.source);
    assert!(src.source.contains("else"), "expected 'else'; source:\n{}", src.source);
    assert!(src.source.contains("self.x = 1"), "expected 'self.x = 1'; source:\n{}", src.source);
    assert!(src.source.contains("-1"), "expected '-1' assignment; source:\n{}", src.source);
    assert!(src.source.contains("self.x = 0"), "expected 'self.x = 0'; source:\n{}", src.source);
}

// ── Multi-statement bodies ────────────────────────────────────────────────────

#[test]
fn test_multiple_statements_in_if_body_all_emitted() {
    let src = full_pipeline(
        "extends Node\nvar alive: bool\nvar health: int\nvar speed: float\nfunc reset():\n    if alive:\n        health = 100\n        speed = 50.0\n"
    );
    assert!(src.source.contains("health = 100"), "expected 'health = 100'; source:\n{}", src.source);
    assert!(src.source.contains("speed = 50"), "expected 'speed = 50'; source:\n{}", src.source);
}

#[test]
fn test_multiple_statements_in_for_body_all_emitted() {
    let src = full_pipeline(
        "extends Node\nvar total: int\nvar count: int\nfunc accumulate():\n    for i in range(5):\n        total += i\n        count += 1\n"
    );
    assert!(src.source.contains("total += i"), "expected 'total += i'; source:\n{}", src.source);
    assert!(src.source.contains("count += 1"), "expected 'count += 1'; source:\n{}", src.source);
}

#[test]
fn test_nested_for_in_while_body_emitted() {
    let src = full_pipeline(
        "extends Node\nvar x: int\nfunc tick():\n    while x > 0:\n        for i in range(3):\n            x -= 1\n"
    );
    // class field `x` → `self.x` in method bodies
    assert!(src.source.contains("while self.x > 0"), "expected 'while self.x > 0'; source:\n{}", src.source);
    assert!(src.source.contains("for i in"), "expected 'for i in'; source:\n{}", src.source);
    assert!(src.source.contains("self.x -= 1"), "expected 'self.x -= 1'; source:\n{}", src.source);
    assert!(!src.source.contains("/* ... */"), "nested body must not be a stub; source:\n{}", src.source);
}

#[test]
fn test_return_inside_if_body_emitted() {
    let src = full_pipeline(
        "extends Node\nvar health: int\nfunc clamp_hp() -> int:\n    if health > 100:\n        return 100\n    return health\n"
    );
    assert!(src.source.contains("return 100"), "expected 'return 100'; source:\n{}", src.source);
}

// ── fn init() edge cases ──────────────────────────────────────────────────────

#[test]
fn test_init_emitted_for_class_without_default_values() {
    // gdext requires explicit fn init for all registered classes.
    // Fields without defaults use Default::default().
    let src = full_pipeline(
        "extends Node\nvar health: int\nvar speed: float\n"
    );
    assert!(
        src.source.contains("fn init("),
        "fn init() must be emitted even when no field has an explicit default; source:\n{}", src.source
    );
    assert!(
        src.source.contains("Default::default()"),
        "fields without defaults must use Default::default(); source:\n{}", src.source
    );
}

#[test]
fn test_init_mixed_fields_some_with_defaults_some_without() {
    let src = full_pipeline(
        "class_name E\nextends Node\n@export var speed: float = 100.0\nvar health: int\n"
    );
    assert!(src.source.contains("fn init("), "expected 'fn init(' in source:\n{}", src.source);
    assert!(src.source.contains("100"), "expected default value 100 in source:\n{}", src.source);
    assert!(
        src.source.contains("Default::default()"),
        "expected 'Default::default()' for field without default; source:\n{}", src.source
    );
}

#[test]
fn test_init_is_inside_trait_impl_block() {
    let src = full_pipeline(
        "class_name Player\nextends CharacterBody2D\n\
         @export var speed: float = 200.0\n\
         @export var health: int = 100\n"
    );
    let init_pos = src.source.find("fn init(");
    let impl_pos = src.source.find("impl ICharacterBody2D for Player");
    assert!(init_pos.is_some(), "expected 'fn init(' in source:\n{}", src.source);
    assert!(impl_pos.is_some(), "expected 'impl ICharacterBody2D for Player' in source:\n{}", src.source);
    assert!(
        impl_pos.unwrap() < init_pos.unwrap(),
        "fn init() should appear after 'impl ICharacterBody2D for Player'; source:\n{}", src.source
    );
}

// ── pass-only body ────────────────────────────────────────────────────────────

#[test]
fn test_pass_only_if_body_emits_empty_block() {
    // gen_body filters out empty strings from pass stmts; when all stmts are
    // pass the block must collapse to {} rather than a stub comment.
    let src = full_pipeline(
        "extends Node\nfunc guard(x: int):\n    if x > 0:\n        pass\n"
    );
    assert!(!src.source.contains("/* ... */"), "pass-only body must not be a stub; source:\n{}", src.source);
    assert!(src.source.contains("if x > 0 {}"), "pass-only body should emit 'if x > 0 {{}}'; source:\n{}", src.source);
}

#[test]
fn test_pass_only_while_body_emits_empty_block() {
    let src = full_pipeline(
        "extends Node\nfunc spin(x: int):\n    while x > 0:\n        pass\n"
    );
    assert!(!src.source.contains("/* ... */"), "pass-only while body must not be a stub; source:\n{}", src.source);
    assert!(src.source.contains("while x > 0 {}"), "pass-only while should emit 'while x > 0 {{}}'; source:\n{}", src.source);
}

// ── compound boolean conditions ───────────────────────────────────────────────

#[test]
fn test_and_condition_in_if_emits_double_ampersand() {
    let src = full_pipeline(
        "extends Node\nfunc check(x: int, y: int):\n    if x > 0 and y > 0:\n        pass\n"
    );
    assert!(
        src.source.contains("&&"),
        "GDScript 'and' should emit '&&'; source:\n{}", src.source
    );
}

#[test]
fn test_or_condition_in_while_emits_double_pipe() {
    let src = full_pipeline(
        "extends Node\nvar alive: bool\nvar invincible: bool\nfunc loop_while_ok():\n    while alive or invincible:\n        pass\n"
    );
    assert!(
        src.source.contains("||"),
        "GDScript 'or' should emit '||'; source:\n{}", src.source
    );
}

// ── unary not ─────────────────────────────────────────────────────────────────

#[test]
fn test_unary_not_in_if_condition_emits_bang() {
    let src = full_pipeline(
        "extends Node\nvar alive: bool\nfunc check():\n    if not alive:\n        pass\n"
    );
    // class field `alive` → `self.alive` in method bodies
    assert!(
        src.source.contains("!(self.alive)") || src.source.contains("!self.alive"),
        "GDScript 'not x' should emit '!self.x' for class fields; source:\n{}", src.source
    );
}

// ── var decl inside a control flow body ──────────────────────────────────────

#[test]
fn test_var_decl_inside_if_body_emitted() {
    let src = full_pipeline(
        "extends Node\nvar x: int\nfunc double_positive():\n    if x > 0:\n        var temp: int = x\n        x = temp\n"
    );
    assert!(src.source.contains("let mut temp"), "expected 'let mut temp' inside if body; source:\n{}", src.source);
    assert!(src.source.contains("x = temp"), "expected 'x = temp' inside if body; source:\n{}", src.source);
}

// ── fn init() — non-numeric default values ───────────────────────────────────

#[test]
fn test_init_string_default_value_emitted() {
    let src = full_pipeline(
        "class_name Actor\nextends Node\n@export var tag: String = \"player\"\n"
    );
    assert!(src.source.contains("fn init("), "expected 'fn init('; source:\n{}", src.source);
    assert!(
        src.source.contains("\"player\""),
        "expected string default '\"player\"' in init; source:\n{}", src.source
    );
}

#[test]
fn test_init_bool_default_value_emitted() {
    let src = full_pipeline(
        "class_name Actor\nextends Node\n@export var alive: bool = true\n"
    );
    assert!(src.source.contains("fn init("), "expected 'fn init('; source:\n{}", src.source);
    assert!(
        src.source.contains("true"),
        "expected bool default 'true' in init; source:\n{}", src.source
    );
}

// ── fn init() — field declaration order preserved ────────────────────────────

#[test]
fn test_init_field_order_matches_declaration_order() {
    let src = full_pipeline(
        "class_name Actor\nextends Node\n\
         @export var alpha: int = 1\n\
         @export var beta: int = 2\n\
         @export var gamma: int = 3\n"
    );
    let alpha_pos = src.source.find("alpha:").expect("alpha field not found");
    let beta_pos  = src.source.find("beta:").expect("beta field not found");
    let gamma_pos = src.source.find("gamma:").expect("gamma field not found");
    assert!(alpha_pos < beta_pos,  "alpha must appear before beta in init; source:\n{}", src.source);
    assert!(beta_pos  < gamma_pos, "beta must appear before gamma in init; source:\n{}", src.source);
}
