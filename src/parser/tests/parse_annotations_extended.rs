use super::*;

// ── @abstract and @static_unload class-level annotations ─────────────────────

#[test]
fn test_abstract_annotation_sets_is_abstract_flag() {
    let file = parse_str("@abstract\nextends Node\n");
    assert!(
        file.is_abstract,
        "expected is_abstract = true when @abstract annotation is present"
    );
}

#[test]
fn test_static_unload_annotation_sets_is_static_unload_flag() {
    let file = parse_str("@static_unload\nextends Node\n");
    assert!(
        file.is_static_unload,
        "expected is_static_unload = true when @static_unload annotation is present"
    );
}

#[test]
fn test_class_without_abstract_has_is_abstract_false() {
    let file = parse_str("extends Node\n");
    assert!(!file.is_abstract, "expected is_abstract = false by default");
}

#[test]
fn test_unknown_annotation_falls_into_unknown_variant() {
    // Unrecognized annotations should not panic; they go into Unknown
    let file = parse_str("@some_future_annotation\nextends Node\n");
    // Just verify it parses without errors (Unknown is fine)
    assert!(file.extends.is_some(), "file should still parse correctly");
}
