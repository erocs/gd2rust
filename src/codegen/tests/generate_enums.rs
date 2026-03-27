use super::*;

#[test]
fn test_enum_declaration_emitted() {
    let src = full_pipeline(
        "extends Node\nenum Direction { NORTH, SOUTH, EAST, WEST }\n"
    );
    assert!(src.source.contains("Direction"), "enum name must appear in output");
    assert!(src.source.contains("NORTH"), "at least one variant must appear in output");
}

#[test]
fn test_enum_explicit_value_emitted() {
    let src = full_pipeline(
        "extends Node\nenum Status { OK = 0, ERR = 1 }\n"
    );
    assert!(
        src.source.contains("OK = 0") || src.source.contains("OK=0"),
        "expected 'OK = 0' in source:\n{}", src.source
    );
}

#[test]
fn test_enum_explicit_value_second_variant_emitted() {
    let src = full_pipeline(
        "extends Node\nenum Status { OK = 0, ERR = 1 }\n"
    );
    assert!(
        src.source.contains("ERR = 1") || src.source.contains("ERR=1"),
        "expected 'ERR = 1' in source:\n{}", src.source
    );
}

#[test]
fn test_enum_mixed_explicit_and_implicit_values() {
    let src = full_pipeline(
        "extends Node\nenum Mode { DEFAULT, FAST = 10, SLOW }\n"
    );
    assert!(
        src.source.contains("FAST = 10") || src.source.contains("FAST=10"),
        "expected 'FAST = 10' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("DEFAULT"),
        "expected DEFAULT variant in source:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Inner enum: import suppression and field type inference
// Real-world issue: enemy.gd defines `enum State { WALKING, DEAD }` in-class.
// The import emitter must not emit `use godot::classes::State;` for it,
// and a field initialized from `State.WALKING` must have type `State` not `Variant`.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_inner_enum_not_imported_as_godot_class() {
    // A GDScript-defined enum is a local Rust type, not a Godot engine class.
    // The import emitter must NOT emit `use godot::classes::State;`.
    let src = full_pipeline("extends Node\nenum State { WALKING, DEAD }\n");
    assert!(
        !src.imports.iter().any(|i| i.contains("classes::State")),
        "inner enum State must not be imported as a Godot engine class: {:?}", src.imports
    );
}

#[test]
fn test_inner_enum_variant_used_in_field_init_not_imported_as_godot_class() {
    // Referencing `State.WALKING` in a field initializer must not trigger a
    // `use godot::classes::State;` import.
    let src = full_pipeline(
        "extends Node\nclass_name Enemy\nenum State { WALKING, DEAD }\nvar _state := State.WALKING\n"
    );
    assert!(
        !src.imports.iter().any(|i| i.contains("classes::State")),
        "State referenced in field init must not be imported as a Godot class: {:?}", src.imports
    );
}

#[test]
fn test_inner_enum_field_walrus_init_inferred_as_enum_type() {
    // `var _state := State.WALKING` uses `:=` walrus inference.
    // The type inferrer must resolve the RHS as the inner enum `State`,
    // so the field is emitted as `_state: State`, not `_state: Variant`.
    let src = full_pipeline(
        "extends Node\nclass_name Enemy\nenum State { WALKING, DEAD }\nvar _state := State.WALKING\n"
    );
    assert!(
        src.source.contains("_state: State"),
        "field initialised from inner enum variant must have type State:\n{}", src.source
    );
    assert!(
        !src.source.contains("_state: Variant"),
        "field initialised from inner enum must not fall back to Variant:\n{}", src.source
    );
}

#[test]
fn test_inner_enum_field_used_in_comparison_matches_enum_type() {
    // `if _state == State.WALKING` — both sides must be the same `State` enum type,
    // not a mismatch between `Variant` and `State`.
    let src = full_pipeline(
        "extends Node\nclass_name Enemy\nenum State { WALKING, DEAD }\nvar _state := State.WALKING\nfunc check():\n    if _state == State.WALKING:\n        pass\n"
    );
    assert!(
        src.source.contains("State::WALKING"),
        "expected State::WALKING in comparison; got:\n{}", src.source
    );
    // Both sides of the comparison must have the same type — no Variant on left
    assert!(
        !src.source.contains("_state: Variant"),
        "field _state must be typed as State not Variant for comparison to work:\n{}", src.source
    );
}
