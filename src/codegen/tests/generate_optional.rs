use super::*;

// ── generate_optional.rs — Phase 11 ──────────────────────────────────────────
//
// Verifies code generation for Optional class fields and their null defaults:
//
//   GDScript:  var player: Node = null
//   TypeMap:   Option<Gd<Node>>
//   Default:   None  (Rust's Option::None)
//
// Also covers narrowed-type usage inside an if-block and ensures the emitted
// Rust is structurally sensible (contains expected tokens, no TODO stubs).
//
// These tests require both Phase 11 features:
//   (a) TypeInferrer produces Optional(Class("Node")) from `= null` on a class field
//   (b) TypeMap already maps Optional(T) → Option<…>  (already present)
//   (c) CodeGen emits `None` for Null expr in Optional context
// ─────────────────────────────────────────────────────────────────────────────

// ── Optional field type maps to Option<Gd<…>> ────────────────────────────────

#[test]
fn test_optional_node_field_emits_option_gd() {
    // `var player: Node = null` must emit a struct field typed `Option<Gd<Node>>`.
    let src = full_pipeline(
        "extends Node\nvar player: Node = null\n"
    );
    assert!(
        src.source.contains("Option<Gd<Node>>"),
        "expected 'Option<Gd<Node>>' in generated source; source:\n{}", src.source
    );
}

#[test]
fn test_optional_node2d_field_emits_option_gd() {
    let src = full_pipeline(
        "extends Node\nvar sprite: Node2D = null\n"
    );
    assert!(
        src.source.contains("Option<Gd<Node2D>>"),
        "expected 'Option<Gd<Node2D>>' in generated source; source:\n{}", src.source
    );
}

// ── Null initializer emits None ───────────────────────────────────────────────

#[test]
fn test_null_initializer_emits_none_in_default() {
    // The null default value on a class field must emit `None` in the
    // generated Rust (e.g. in the `fn default()` impl or field initializer).
    let src = full_pipeline(
        "extends Node\nvar player: Node = null\n"
    );
    assert!(
        src.source.contains("None"),
        "expected 'None' in generated source for null default; source:\n{}", src.source
    );
}

// ── Multiple optional fields ──────────────────────────────────────────────────

#[test]
fn test_two_optional_fields_both_emit_option() {
    let src = full_pipeline(
        "extends Node\nvar a: Node = null\nvar b: Node2D = null\n"
    );
    assert!(
        src.source.contains("Option<Gd<Node>>"),
        "expected 'Option<Gd<Node>>' for field a; source:\n{}", src.source
    );
    assert!(
        src.source.contains("Option<Gd<Node2D>>"),
        "expected 'Option<Gd<Node2D>>' for field b; source:\n{}", src.source
    );
}

// ── Non-null class field still emits Gd<…> ───────────────────────────────────

#[test]
fn test_non_null_class_field_emits_gd_not_option() {
    // `var label: Label` (no null init) must emit `Gd<Label>`, not `Option<…>`.
    let src = full_pipeline(
        "extends Node\nvar label: Label\n"
    );
    assert!(
        src.source.contains("Gd<Label>"),
        "expected 'Gd<Label>' for non-null class field; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("Option<Gd<Label>>"),
        "non-null class field must not emit Option<…>; source:\n{}", src.source
    );
}

// ── Optional field: no TODO stubs ────────────────────────────────────────────

#[test]
fn test_optional_field_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nvar player: Node = null\n"
    );
    assert!(
        !src.source.contains("TODO"),
        "Optional field must not emit TODO stubs; source:\n{}", src.source
    );
}

// ── is-narrowing generates valid Rust ────────────────────────────────────────

#[test]
fn test_is_narrowing_in_if_no_fatal_error() {
    // `if x is Node:` must pass through the full pipeline without fatal errors.
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc f(x: Object) -> void:\n    if x is Node:\n        pass\n",
        std::path::PathBuf::from("test.gd"),
    );
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &std::collections::HashSet::new(),
    );
    assert!(
        !errors.iter().any(|e| e.is_fatal()),
        "is-narrowing must not cause fatal codegen errors: {:?}", errors
    );
    assert!(!src.source.is_empty(), "expected non-empty output for is-narrowing");
}

// ── Optional field + narrowing: round-trip ────────────────────────────────────

#[test]
fn test_optional_field_with_null_check_no_fatal_error() {
    // A class with an Optional field and a null-check guard must compile
    // through the full pipeline without fatal errors.
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(
        "extends Node\nvar target: Node = null\nfunc f() -> void:\n    if target != null:\n        target.queue_free()\n",
        std::path::PathBuf::from("test.gd"),
    );
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &std::collections::HashSet::new(),
    );
    assert!(
        !errors.iter().any(|e| e.is_fatal()),
        "Optional field with null check must not cause fatal codegen errors: {:?}", errors
    );
    assert!(
        src.source.contains("Option<Gd<Node>>"),
        "expected 'Option<Gd<Node>>' in output; source:\n{}", src.source
    );
}
