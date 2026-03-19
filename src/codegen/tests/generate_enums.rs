use super::*;

#[test]
fn test_enum_declaration_emitted() {
    let src = full_pipeline(
        "extends Node\nenum Direction { NORTH, SOUTH, EAST, WEST }\n"
    );
    assert!(src.source.contains("Direction"), "enum name must appear in output");
    assert!(src.source.contains("NORTH"), "at least one variant must appear in output");
}
