use super::*;

#[test]
fn test_parse_extends_simple() {
    let file = parse_str("extends Node2D\n");
    assert_eq!(
        file.extends.as_ref().map(|s| s.value.as_str()),
        Some("Node2D")
    );
}

#[test]
fn test_parse_extends_base_class() {
    let file = parse_str("extends CharacterBody2D\n");
    assert_eq!(
        file.extends.as_ref().map(|s| s.value.as_str()),
        Some("CharacterBody2D")
    );
}

#[test]
fn test_parse_no_extends_is_none() {
    let file = parse_str("var x: int\n");
    assert!(file.extends.is_none());
}

#[test]
fn test_parse_class_name() {
    let file = parse_str("class_name MyPlayer\n");
    assert_eq!(
        file.class_name.as_ref().map(|s| s.value.as_str()),
        Some("MyPlayer")
    );
}

#[test]
fn test_parse_no_class_name_is_none() {
    let file = parse_str("extends Node\n");
    assert!(file.class_name.is_none());
}

#[test]
fn test_parse_class_name_and_extends() {
    let file = parse_str("class_name Player\nextends CharacterBody2D\n");
    assert_eq!(
        file.class_name.as_ref().map(|s| s.value.as_str()),
        Some("Player")
    );
    assert_eq!(
        file.extends.as_ref().map(|s| s.value.as_str()),
        Some("CharacterBody2D")
    );
}

#[test]
fn test_parse_empty_file_has_no_items() {
    let file = parse_str("");
    assert!(file.items.is_empty());
    assert!(file.class_name.is_none());
    assert!(file.extends.is_none());
}

#[test]
fn test_parse_multiple_items_count() {
    let file = parse_str(
        "var x: int\nvar y: float\nfunc f():\n    pass\n",
    );
    assert_eq!(file.items.len(), 3);
}
