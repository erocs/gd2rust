use super::*;

#[test]
fn test_get_known_class_returns_some() {
    let r = registry_with(&["Node"]);
    assert!(r.get("Node").is_some());
}

#[test]
fn test_get_unknown_class_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.get("FakeClass").is_none());
}

#[test]
fn test_get_returns_entry_with_correct_name() {
    let r = registry_with(&["Node2D"]);
    assert_eq!(r.get("Node2D").unwrap().name, "Node2D");
}

#[test]
fn test_is_known_true_for_registered_class() {
    let r = registry_with(&["Node"]);
    assert!(r.is_known("Node"));
}

#[test]
fn test_is_known_false_for_unregistered_class() {
    let r = registry_with(&["Node"]);
    assert!(!r.is_known("Player"));
}

#[test]
fn test_get_empty_string_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.get("").is_none());
}

#[test]
fn test_is_known_false_for_empty_string() {
    let r = registry_with(&["Node"]);
    assert!(!r.is_known(""));
}

#[test]
fn test_get_node_has_builtin_source() {
    let r = registry_with(&["Node"]);
    assert_eq!(r.get("Node").unwrap().source, ClassSource::Builtin);
}
