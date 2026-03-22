use super::*;

// ── StringName literal codegen: &"name" → StringName::from("name") ───────────

#[test]
fn test_stringname_lit_emits_stringname_from() {
    let src = full_pipeline(
        "extends Node\nfunc f() -> StringName:\n    return &\"my_signal\"\n"
    );
    assert!(
        src.source.contains("StringName::from"),
        "expected 'StringName::from' in output:\n{}", src.source
    );
}

#[test]
fn test_stringname_lit_contains_inner_string_value() {
    let src = full_pipeline(
        "extends Node\nfunc f() -> StringName:\n    return &\"pressed\"\n"
    );
    assert!(
        src.source.contains("\"pressed\""),
        "expected inner string value 'pressed' in output:\n{}", src.source
    );
}

#[test]
fn test_stringname_lit_does_not_emit_plain_string_without_wrapper() {
    // Must emit StringName::from("x"), not just "x"
    let src = full_pipeline(
        "extends Node\nfunc f() -> StringName:\n    return &\"x\"\n"
    );
    // Verify StringName::from wraps the value
    assert!(
        src.source.contains("StringName::from(\"x\")"),
        "expected StringName::from(\"x\") in output:\n{}", src.source
    );
}

#[test]
fn test_stringname_as_var_default_emits_stringname_from() {
    let src = full_pipeline(
        "extends Node\nvar group_name: StringName = &\"enemies\"\n"
    );
    assert!(
        src.source.contains("StringName::from"),
        "expected StringName::from in field default:\n{}", src.source
    );
}
