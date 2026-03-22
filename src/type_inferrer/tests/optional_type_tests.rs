use super::*;

// ── optional_type_tests.rs — Phase 11 ────────────────────────────────────────
//
// Verifies that a ClassVar with a class type-hint and a null default value is
// inferred as `InferredType::Optional(Box<Class("…")>)`, not as `Class("…")`.
//
//   GDScript:  var x: Node = null
//   Inferred:  Optional(Class("Node"))
//   TypeMap:   Option<Gd<Node>>
//
// The `Optional` variant already exists in `InferredType`.  The gap being
// tested here is that the TypeInferrer does not currently produce it: when a
// type-hint is present the initializer is checked only for the annotated type,
// ignoring a null literal.  Phase 11 fixes `process_class_var` to detect a
// null initializer on a class-typed field and wrap the type in Optional.
//
// Tests also verify that:
//   - a null initializer on a *primitive*-typed field does not wrap in Optional
//   - a non-null initializer on a class field yields the plain Class type
//   - Optional(T) equality uses the correct inner type
// ─────────────────────────────────────────────────────────────────────────────

// ── Helper ────────────────────────────────────────────────────────────────────

/// Find the ClassVar with the given name in the top-level items.
fn get_class_var<'a>(result: &'a InferResult, name: &str) -> &'a crate::ast::ClassVar {
    result.file.items.iter()
        .filter_map(|i| i.as_class_var())
        .find(|cv| cv.name.value == name)
        .unwrap_or_else(|| panic!("expected ClassVar '{}' in file items", name))
}

// ── Null initializer on class-typed field → Optional ─────────────────────────

#[test]
fn test_null_init_class_hint_infers_optional() {
    // `var player: Node = null` must produce Optional(Class("Node")).
    let result = infer_str(
        "extends Node\nvar player: Node = null\n"
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let cv = get_class_var(&result, "player");
    assert_eq!(
        cv.inferred_type,
        Some(InferredType::Optional(Box::new(InferredType::Class("Node".to_string())))),
        "var player: Node = null must infer as Optional(Class(\"Node\")); got {:?}",
        cv.inferred_type
    );
}

#[test]
fn test_null_init_node2d_hint_infers_optional() {
    // Works for any class, not just Node.
    let result = infer_str(
        "extends Node\nvar sprite: Node2D = null\n"
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let cv = get_class_var(&result, "sprite");
    assert_eq!(
        cv.inferred_type,
        Some(InferredType::Optional(Box::new(InferredType::Class("Node2D".to_string())))),
        "var sprite: Node2D = null must infer as Optional(Class(\"Node2D\")); got {:?}",
        cv.inferred_type
    );
}

// ── Multiple optional fields in one class ─────────────────────────────────────

#[test]
fn test_multiple_null_init_class_fields_all_optional() {
    // All class-typed fields with null defaults must be Optional.
    let result = infer_str(
        "extends Node\nvar a: Node = null\nvar b: Node2D = null\n"
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    for name in &["a", "b"] {
        let cv = get_class_var(&result, name);
        assert!(
            matches!(
                cv.inferred_type,
                Some(InferredType::Optional(_))
            ),
            "field '{}' with null init must be Optional; got {:?}", name, cv.inferred_type
        );
    }
}

// ── Non-null class field stays plain Class ────────────────────────────────────

#[test]
fn test_non_null_class_field_stays_class_not_optional() {
    // `var label: Label` with no initializer must NOT become Optional —
    // only a null literal triggers the Optional wrap.
    let result = infer_str(
        "extends Node\nvar label: Label\n"
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let cv = get_class_var(&result, "label");
    assert_eq!(
        cv.inferred_type,
        Some(InferredType::Class("Label".to_string())),
        "var label: Label with no init must remain Class(\"Label\"); got {:?}",
        cv.inferred_type
    );
}

// ── Null initializer on primitive-typed field: no change ─────────────────────

#[test]
fn test_null_init_on_int_hint_does_not_wrap_optional() {
    // `var score: int = null` — primitives cannot be null in well-typed GDScript.
    // The inferrer should not wrap int in Optional; it may keep Int or produce
    // a diagnostic, but must not produce Optional(Int).
    let result = infer_str(
        "extends Node\nvar score: int = null\n"
    );
    let cv = get_class_var(&result, "score");
    assert_ne!(
        cv.inferred_type,
        Some(InferredType::Optional(Box::new(InferredType::Int))),
        "var score: int = null must not produce Optional(Int); got {:?}",
        cv.inferred_type
    );
}

// ── Null initializer without type hint: stays Variant ────────────────────────

#[test]
fn test_null_init_no_type_hint_stays_variant() {
    // `var x = null` (no type hint) must infer as Variant, not Optional.
    let result = infer_str(
        "extends Node\nvar x = null\n"
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let cv = get_class_var(&result, "x");
    assert_eq!(
        cv.inferred_type,
        Some(InferredType::Variant),
        "var x = null with no type hint must infer as Variant; got {:?}",
        cv.inferred_type
    );
}
