use super::*;

#[test]
fn test_imports_deduplicated_on_repeated_print_calls() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print(\"a\")\n    print(\"b\")\n"
    );
    // Any godot-related import should appear at most once
    let godot_import_count = src.imports.iter()
        .filter(|i| i.contains("godot"))
        .count();
    assert!(godot_import_count <= 1, "duplicate godot import: {:?}", src.imports);
}

#[test]
fn test_into_full_source_imports_appear_before_source_body() {
    // Imports must be positioned before the source body in the combined output
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print(\"a\")\n    print(\"b\")\n"
    );
    // Capture import text before consuming src
    let first_import = src.imports.first().cloned();
    let full = src.into_full_source();
    if let Some(import) = first_import {
        let import_pos = full.find(import.as_str()).unwrap();
        // Source body contains the struct or impl — find any landmark from the body
        let body_pos = full.find("fn ready").or_else(|| full.find("struct ")).unwrap();
        assert!(import_pos < body_pos, "imports must appear before source body");
    }
    // If no imports were emitted the test is vacuously satisfied
}
