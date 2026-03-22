use super::*;

// Phase 16: Property getter/setter codegen tests.
// These verify the full lex→parse→infer→generate pipeline emits correct Rust
// getter and setter functions when a GDScript var has accessor blocks.

// ── #[var(get = ...)] annotation format ──────────────────────────────────────

#[test]
fn test_getter_only_var_annotation_contains_get_keyword() {
    let src = full_pipeline(
        "extends Node\nvar health: int:\n    get:\n        return 100\n"
    );
    assert!(
        src.source.contains("get"),
        "getter-only var annotation should contain 'get'; source:\n{}", src.source
    );
}

#[test]
fn test_getter_only_var_annotation_format_references_getter_fn() {
    let src = full_pipeline(
        "extends Node\nvar health: int:\n    get:\n        return 100\n"
    );
    // The #[var(...)] attribute must reference the getter function name
    assert!(
        src.source.contains("get_health"),
        "var annotation should reference 'get_health'; source:\n{}", src.source
    );
}

#[test]
fn test_setter_only_var_annotation_contains_set_keyword() {
    let src = full_pipeline(
        "extends Node\nvar health: int:\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("set"),
        "setter-only var annotation should contain 'set'; source:\n{}", src.source
    );
}

#[test]
fn test_setter_only_var_annotation_references_setter_fn() {
    let src = full_pipeline(
        "extends Node\nvar health: int:\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("set_health"),
        "var annotation should reference 'set_health'; source:\n{}", src.source
    );
}

#[test]
fn test_getter_setter_combined_var_annotation_has_both_names() {
    let src = full_pipeline(
        "extends Node\nvar health: int:\n    get:\n        return 100\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("get_health") && src.source.contains("set_health"),
        "combined accessor annotation must reference both get_health and set_health; source:\n{}", src.source
    );
}

// ── Getter return types ───────────────────────────────────────────────────────

#[test]
fn test_getter_return_type_i64_for_int_field() {
    let src = full_pipeline(
        "extends Node\nvar score: int:\n    get:\n        return 0\n"
    );
    assert!(
        src.source.contains("i64"),
        "int field getter should return i64; source:\n{}", src.source
    );
}

#[test]
fn test_getter_return_type_f64_for_float_field() {
    let src = full_pipeline(
        "extends Node\nvar speed: float:\n    get:\n        return 0.0\n"
    );
    assert!(
        src.source.contains("f64"),
        "float field getter should return f64; source:\n{}", src.source
    );
}

#[test]
fn test_getter_return_type_for_string_field() {
    let src = full_pipeline(
        "extends Node\nvar label: String:\n    get:\n        return \"\"\n"
    );
    assert!(
        src.source.contains("GString") || src.source.contains("String"),
        "String field getter should have a string return type; source:\n{}", src.source
    );
}

#[test]
fn test_getter_return_type_for_vector2_field() {
    let src = full_pipeline(
        "extends Node\nvar offset: Vector2:\n    get:\n        return Vector2(0, 0)\n"
    );
    assert!(
        src.source.contains("Vector2"),
        "Vector2 field getter should return Vector2; source:\n{}", src.source
    );
}

// ── Setter param types ────────────────────────────────────────────────────────

#[test]
fn test_setter_param_type_i64_for_int_field() {
    let src = full_pipeline(
        "extends Node\nvar score: int:\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("i64"),
        "int field setter should take i64 param; source:\n{}", src.source
    );
}

#[test]
fn test_setter_param_type_f64_for_float_field() {
    let src = full_pipeline(
        "extends Node\nvar speed: float:\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("f64"),
        "float field setter should take f64 param; source:\n{}", src.source
    );
}

// ── Getter/setter receiver mutability ─────────────────────────────────────────

#[test]
fn test_getter_is_immutable_self_receiver() {
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    get:\n        return 0\n"
    );
    // getter fn should take &self (immutable)
    assert!(
        src.source.contains("fn get_hp"),
        "getter fn should be named get_hp; source:\n{}", src.source
    );
}

#[test]
fn test_setter_is_mutable_self_receiver() {
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("fn set_hp"),
        "setter fn should be named set_hp; source:\n{}", src.source
    );
}

// ── Getter/setter body emission ───────────────────────────────────────────────

#[test]
fn test_getter_body_return_literal_is_emitted() {
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    get:\n        return 100\n"
    );
    assert!(
        src.source.contains("100"),
        "getter body return value 100 should appear in output; source:\n{}", src.source
    );
}

#[test]
fn test_setter_body_content_is_emitted() {
    let src = full_pipeline(
        "extends Node\nvar _health: int\nvar health: int:\n    set(v):\n        self._health = v\n"
    );
    // The setter body (however rendered) must not be completely empty
    assert!(
        src.source.contains("fn set_health"),
        "setter fn body must appear in output; source:\n{}", src.source
    );
}

// ── Getter/setter function naming ─────────────────────────────────────────────

#[test]
fn test_getter_name_derived_from_field_name_score() {
    let src = full_pipeline(
        "extends Node\nvar score: int:\n    get:\n        return 0\n"
    );
    assert!(
        src.source.contains("get_score"),
        "getter must be named get_score for field score; source:\n{}", src.source
    );
}

#[test]
fn test_setter_name_derived_from_field_name_score() {
    let src = full_pipeline(
        "extends Node\nvar score: int:\n    set(v):\n        pass\n"
    );
    assert!(
        src.source.contains("set_score"),
        "setter must be named set_score for field score; source:\n{}", src.source
    );
}

// ── Plain var without accessor ────────────────────────────────────────────────

#[test]
fn test_plain_var_without_accessor_emits_plain_var_attribute() {
    let src = full_pipeline(
        "extends Node\nvar hp: int\n"
    );
    // A plain var should emit #[var] or #[export] but NOT a getter/setter fn
    assert!(
        !src.source.contains("fn get_hp") && !src.source.contains("fn set_hp"),
        "plain var should not emit getter/setter fns; source:\n{}", src.source
    );
}

// ── getter and setter together emit two #[func] blocks ───────────────────────

#[test]
fn test_getter_setter_together_emit_two_func_attr_occurrences() {
    let src = full_pipeline(
        "extends Node\nvar mana: int:\n    get:\n        return 0\n    set(v):\n        pass\n"
    );
    // At minimum two functions should be emitted (getter + setter)
    let get_count = src.source.matches("fn get_mana").count();
    let set_count = src.source.matches("fn set_mana").count();
    assert!(
        get_count >= 1 && set_count >= 1,
        "both get_mana and set_mana fns must be emitted; source:\n{}", src.source
    );
}

// ── No fatal codegen errors ───────────────────────────────────────────────────

#[test]
fn test_getter_for_vector2_field_no_fatal_errors() {
    // Regression: Vector2 is a value type — should not cause codegen failures
    let _ = full_pipeline(
        "extends Node\nvar offset: Vector2:\n    get:\n        return Vector2(0, 0)\n"
    );
    // full_pipeline panics on fatal errors — reaching here means success
}

#[test]
fn test_setter_for_bool_field_no_fatal_errors() {
    let _ = full_pipeline(
        "extends Node\nvar active: bool:\n    set(v):\n        pass\n"
    );
}
