use super::*;

// ── @abstract annotation codegen ─────────────────────────────────────────────

#[test]
fn test_abstract_annotation_emits_comment() {
    let src = full_pipeline(
        "@abstract\nextends Node\n"
    );
    assert!(
        src.source.contains("//"),
        "expected a comment for @abstract annotation:\n{}", src.source
    );
}

#[test]
fn test_abstract_annotation_comment_contains_abstract() {
    let src = full_pipeline(
        "@abstract\nextends Node\n"
    );
    assert!(
        src.source.to_lowercase().contains("abstract"),
        "expected 'abstract' mentioned in comment:\n{}", src.source
    );
}

// ── @static_unload annotation codegen ────────────────────────────────────────

#[test]
fn test_static_unload_annotation_emits_comment() {
    let src = full_pipeline(
        "@static_unload\nextends Node\n"
    );
    assert!(
        src.source.contains("//"),
        "expected a comment for @static_unload annotation:\n{}", src.source
    );
}

#[test]
fn test_static_unload_annotation_comment_contains_static_unload() {
    let src = full_pipeline(
        "@static_unload\nextends Node\n"
    );
    assert!(
        src.source.to_lowercase().contains("static_unload") || src.source.to_lowercase().contains("static unload"),
        "expected 'static_unload' mentioned in comment:\n{}", src.source
    );
}
