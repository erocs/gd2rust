use super::*;

#[test]
fn test_derive_godot_class_attribute_in_output() {
    let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
    assert!(
        src.source.contains("#[derive(GodotClass)]"),
        "expected '#[derive(GodotClass)]' in source:\n{}", src.source
    );
}

#[test]
fn test_class_base_attribute_in_output() {
    let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
    assert!(
        src.source.contains("#[class(base = CharacterBody2D)]"),
        "expected '#[class(base = CharacterBody2D)]' in source:\n{}", src.source
    );
}

#[test]
fn test_base_field_named_base_in_struct() {
    // gdext requires a field named `base` of type Base<T>
    let src = full_pipeline("extends Node\n");
    assert!(
        src.source.contains("base: Base<Node>"),
        "expected 'base: Base<Node>' field in source:\n{}", src.source
    );
}

#[test]
fn test_no_extends_defaults_to_refcounted() {
    // When no `extends` is present the base defaults to RefCounted
    let src = full_pipeline("class_name MyClass\n");
    assert!(
        src.source.contains("Base<RefCounted>"),
        "expected 'Base<RefCounted>' when no extends in source:\n{}", src.source
    );
}

#[test]
fn test_struct_emitted_with_pub_keyword() {
    let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
    assert!(
        src.source.contains("pub struct Player"),
        "expected 'pub struct Player' in source:\n{}", src.source
    );
}

#[test]
fn test_struct_has_base_field_from_extends() {
    let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
    assert!(
        src.source.contains("Base<CharacterBody2D>"),
        "expected 'Base<CharacterBody2D>' in source:\n{}", src.source
    );
}

#[test]
fn test_class_name_set_in_generated_source() {
    let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
    assert_eq!(src.class_name, "Player");
}

#[test]
fn test_extends_node_produces_base_node() {
    let src = full_pipeline("class_name Enemy\nextends Node\n");
    assert!(
        src.source.contains("Base<Node>"),
        "expected 'Base<Node>' in source:\n{}", src.source
    );
}

#[test]
fn test_extends_node2d_produces_base_node2d() {
    let src = full_pipeline("extends Node2D\n");
    assert!(
        src.source.contains("Base<Node2D>"),
        "expected 'Base<Node2D>' in source:\n{}", src.source
    );
}

#[test]
fn test_class_name_empty_when_no_class_name_declaration() {
    // When no `class_name` statement is present, GeneratedSource.class_name must be ""
    // (the caller derives a name from the file stem before writing to disk).
    let src = full_pipeline("extends Node2D\n");
    assert_eq!(
        src.class_name, "",
        "class_name should be empty string when no class_name declaration is present"
    );
}
