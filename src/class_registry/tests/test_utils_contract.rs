use super::*;

#[test]
fn test_registry_with_single_class_is_known() {
    let r = registry_with(&["Node"]);
    assert!(r.is_known("Node"));
}

#[test]
fn test_registry_with_multiple_classes_all_known() {
    let r = registry_with(&["Node", "Node2D", "CharacterBody2D"]);
    assert!(r.is_known("Node"));
    assert!(r.is_known("Node2D"));
    assert!(r.is_known("CharacterBody2D"));
}

#[test]
fn test_registry_with_empty_slice_builds_ok() {
    // Should not panic; produces a registry with no extra classes
    let _ = registry_with(&[]);
}

#[test]
fn test_class_entry_helper_sets_name() {
    let e = class_entry("Player", "CharacterBody2D", &[]);
    assert_eq!(e.name, "Player");
}

#[test]
fn test_class_entry_helper_sets_parent() {
    let e = class_entry("Player", "CharacterBody2D", &[]);
    assert_eq!(e.parent, Some("CharacterBody2D".to_string()));
}

#[test]
fn test_class_entry_helper_virtual_methods_present() {
    let e = class_entry("Player", "Node", &["_ready", "_process"]);
    let virtual_names: Vec<&str> = e.methods.iter()
        .filter(|m| m.is_virtual)
        .map(|m| m.name.as_str())
        .collect();
    assert!(virtual_names.contains(&"_ready"));
    assert!(virtual_names.contains(&"_process"));
}

#[test]
fn test_class_entry_helper_no_virtual_methods_when_empty() {
    let e = class_entry("Player", "Node", &[]);
    assert!(!e.methods.iter().any(|m| m.is_virtual));
}

#[test]
fn test_class_entry_helper_source_is_user_defined() {
    let e = class_entry("Player", "Node", &[]);
    assert!(matches!(e.source, ClassSource::UserDefined { .. }));
}

#[test]
fn test_class_entry_helper_is_not_singleton() {
    let e = class_entry("Player", "Node", &[]);
    assert!(!e.is_singleton);
}
