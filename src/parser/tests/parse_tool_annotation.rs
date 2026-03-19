use super::*;

#[test]
fn test_tool_at_top_of_file_sets_file_is_tool() {
    // @tool is a file-level annotation; the parser must set file.is_tool = true.
    // Fails to compile until `pub is_tool: bool` is added to `ast::File`.
    let file = parse_str("@tool\nextends Node\n");
    assert!(file.is_tool, "expected file.is_tool == true when @tool is present");
}

#[test]
fn test_no_tool_annotation_leaves_is_tool_false() {
    let file = parse_str("extends Node\n");
    assert!(!file.is_tool, "expected file.is_tool == false when @tool is absent");
}

#[test]
fn test_tool_annotation_not_on_var() {
    // @tool at the top of the file must set file.is_tool, NOT be stored as
    // a ClassVar annotation.  This verifies the parser handles @tool as
    // file-level rather than attaching it to the next variable declaration.
    let file = parse_str("@tool\nextends Node\nvar x: int\n");
    assert!(file.is_tool, "expected file.is_tool == true");
    let cv = file.items.iter()
        .find_map(|i| i.as_class_var())
        .expect("expected a ClassVar in items");
    assert!(
        !cv.annotations.contains(&Annotation::Tool),
        "@tool must not appear in ClassVar annotations when it is a file-level annotation"
    );
}
