use super::*;

#[test]
fn test_tool_class_has_tool_in_class_attr() {
    // @tool at the top of a GDScript file must produce `#[class(tool, base = Node)]`
    // on the generated struct.
    let src = full_pipeline("@tool\nextends Node\nclass_name ToolClass\n");
    assert!(
        src.source.contains("#[class(tool, base = Node)]"),
        "expected '#[class(tool, base = Node)]' in source:\n{}", src.source
    );
}

#[test]
fn test_tool_class_has_tool_before_base() {
    // `tool` must appear before `base` inside the `#[class(...)]` attribute.
    let src = full_pipeline("@tool\nextends Node\nclass_name ToolClass\n");
    let class_attr_start = src.source.find("#[class(").expect("#[class( not found");
    let class_attr = &src.source[class_attr_start..];
    let tool_pos = class_attr.find("tool").expect("'tool' not found in class attr");
    let base_pos = class_attr.find("base").expect("'base' not found in class attr");
    assert!(
        tool_pos < base_pos,
        "'tool' must appear before 'base' inside #[class(...)], got: {}",
        &class_attr[..class_attr.find(']').unwrap_or(60).min(80)]
    );
}

#[test]
fn test_non_tool_class_has_no_tool_in_class_attr() {
    // A class without @tool must NOT emit `tool` inside #[class(...)].
    let src = full_pipeline("extends Node\nclass_name RegularClass\n");
    assert!(
        !src.source.contains("#[class(tool"),
        "expected no 'tool' in #[class(...)] for non-tool class:\n{}", src.source
    );
}
