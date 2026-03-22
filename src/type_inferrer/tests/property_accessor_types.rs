use super::*;

// Phase 16: TypeInferrer tests for property getter/setter accessor types.
// Verifies that the inferrer correctly handles accessor blocks in var declarations.

// ── int field getter body ──────────────────────────────────────────────────────

#[test]
fn test_getter_body_return_int_literal_no_error() {
    let result = infer_str(
        "extends Node\nvar health: int:\n    get:\n        return 100\n"
    );
    assert!(
        no_errors(&result),
        "getter returning int literal should have no errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_getter_return_type_matches_int_field_annotation() {
    let result = infer_str(
        "extends Node\nvar score: int:\n    get:\n        return 0\n"
    );
    assert!(
        no_errors(&result),
        "int field getter with matching return type should have no errors: {:?}", result.diagnostics
    );
}

// ── int field setter body ──────────────────────────────────────────────────────

#[test]
fn test_setter_param_matches_int_field_no_error() {
    let result = infer_str(
        "extends Node\nvar score: int:\n    set(v):\n        pass\n"
    );
    assert!(
        no_errors(&result),
        "int field setter should have no errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_setter_body_assignment_to_backing_field_no_error() {
    let result = infer_str(
        "extends Node\nvar _score: int\nvar score: int:\n    set(v):\n        self._score = v\n"
    );
    assert!(
        no_errors(&result),
        "setter assigning to backing field should have no errors: {:?}", result.diagnostics
    );
}

// ── float field accessors ──────────────────────────────────────────────────────

#[test]
fn test_getter_return_type_float_field_no_error() {
    let result = infer_str(
        "extends Node\nvar speed: float:\n    get:\n        return 1.0\n"
    );
    assert!(
        no_errors(&result),
        "float field getter should have no errors: {:?}", result.diagnostics
    );
}

#[test]
fn test_setter_param_float_field_no_error() {
    let result = infer_str(
        "extends Node\nvar speed: float:\n    set(v):\n        pass\n"
    );
    assert!(
        no_errors(&result),
        "float field setter should have no errors: {:?}", result.diagnostics
    );
}

// ── String field accessor ──────────────────────────────────────────────────────

#[test]
fn test_getter_return_type_string_field_no_error() {
    let result = infer_str(
        "extends Node\nvar label: String:\n    get:\n        return \"\"\n"
    );
    assert!(
        no_errors(&result),
        "String field getter should have no errors: {:?}", result.diagnostics
    );
}

// ── Getter body referencing self field ────────────────────────────────────────

#[test]
fn test_getter_body_referencing_self_backing_field_no_error() {
    let result = infer_str(
        "extends Node\nvar _hp: int\nvar hp: int:\n    get:\n        return self._hp\n"
    );
    assert!(
        no_errors(&result),
        "getter reading self._hp should have no errors: {:?}", result.diagnostics
    );
}

// ── Getter and setter both present ────────────────────────────────────────────

#[test]
fn test_getter_and_setter_together_no_error() {
    let result = infer_str(
        "extends Node\nvar mana: int:\n    get:\n        return 0\n    set(v):\n        pass\n"
    );
    assert!(
        no_errors(&result),
        "getter and setter together should produce no errors: {:?}", result.diagnostics
    );
}

// ── Plain var without accessor ────────────────────────────────────────────────

#[test]
fn test_plain_var_without_accessor_no_error() {
    let result = infer_str(
        "extends Node\nvar hp: int\n"
    );
    assert!(
        no_errors(&result),
        "plain var without accessor should produce no errors: {:?}", result.diagnostics
    );
}
