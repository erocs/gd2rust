use super::*;

#[test]
fn test_empty_dict_literal_emits_dictionary_new() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Dictionary:\n    return {}\n"
    );
    assert!(
        src.source.contains("Dictionary::new()"),
        "expected 'Dictionary::new()' in source:\n{}", src.source
    );
}

#[test]
fn test_empty_dict_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Dictionary:\n    return {}\n"
    );
    assert!(
        !src.source.contains("TODO: dict literal"),
        "expected no dict TODO in source:\n{}", src.source
    );
}

#[test]
fn test_dict_with_entries_emits_set_calls() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Dictionary:\n    return {\"key\": 1}\n"
    );
    assert!(
        src.source.contains("Dictionary::new()") || src.source.contains("_d"),
        "expected dictionary construction in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO: dict literal"),
        "expected no dict TODO in source:\n{}", src.source
    );
}

#[test]
fn test_dict_with_entries_emits_set_method() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Dictionary:\n    return {\"a\": 1}\n"
    );
    assert!(
        src.source.contains(".set(") || src.source.contains("insert("),
        "expected .set( or insert( in source:\n{}", src.source
    );
}
