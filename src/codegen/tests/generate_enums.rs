use super::*;

#[test]
fn test_enum_declaration_emitted() {
    let src = full_pipeline(
        "extends Node\nenum Direction { NORTH, SOUTH, EAST, WEST }\n"
    );
    assert!(src.source.contains("Direction"), "enum name must appear in output");
    assert!(src.source.contains("NORTH"), "at least one variant must appear in output");
}

// ── Phase 5 tests: explicit enum values ───────────────────────────────────────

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
