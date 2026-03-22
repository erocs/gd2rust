use super::*;

// ── Triple-quoted multiline string codegen ────────────────────────────────────

#[test]
fn test_multiline_string_emits_raw_string_literal() {
    // """hello\nworld""" should produce a raw string r#"..."#
    let src = full_pipeline(
        "extends Node\nfunc text() -> String:\n    return \"\"\"hello\nworld\"\"\"\n"
    );
    assert!(
        src.source.contains("r#\"") || src.source.contains("r\""),
        "expected raw string literal (r#) for multiline string:\n{}", src.source
    );
}

#[test]
fn test_singleline_string_still_emits_regular_string() {
    let src = full_pipeline(
        "extends Node\nfunc text() -> String:\n    return \"hello\"\n"
    );
    // A single-line string should NOT be wrapped in r# raw syntax
    assert!(
        src.source.contains("\"hello\""),
        "expected regular string literal for single-line string:\n{}", src.source
    );
}

#[test]
fn test_multiline_string_value_content_is_preserved() {
    let src = full_pipeline(
        "extends Node\nfunc text() -> String:\n    return \"\"\"hello\nworld\"\"\"\n"
    );
    assert!(
        src.source.contains("hello") && src.source.contains("world"),
        "expected both 'hello' and 'world' in multiline string output:\n{}", src.source
    );
}
