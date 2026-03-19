use super::*;

#[test]
fn test_inheritance_chain_includes_self() {
    let r = registry_with(&["Node", "Node2D"]);
    let chain = r.inheritance_chain("Node2D");
    assert!(chain.iter().any(|e| e.name == "Node2D"));
}

#[test]
fn test_inheritance_chain_includes_ancestor() {
    let r = registry_with(&["Node", "Node2D"]);
    let chain = r.inheritance_chain("Node2D");
    assert!(chain.iter().any(|e| e.name == "Node"));
}

#[test]
fn test_inheritance_chain_most_derived_is_first() {
    let r = registry_with(&["Node", "Node2D"]);
    let chain = r.inheritance_chain("Node2D");
    assert!(!chain.is_empty());
    assert_eq!(chain[0].name, "Node2D");
}

#[test]
fn test_inheritance_chain_unknown_class_returns_empty() {
    let r = registry_with(&["Node"]);
    assert!(r.inheritance_chain("NonexistentClass").is_empty());
}

#[test]
fn test_inheritance_chain_object_has_length_one() {
    let r = registry_with(&["Object"]);
    let chain = r.inheritance_chain("Object");
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].name, "Object");
}

#[test]
fn test_inheritance_chain_deep_includes_object() {
    let r = registry_with(&["Object", "Node", "Node2D", "CharacterBody2D"]);
    let chain = r.inheritance_chain("CharacterBody2D");
    assert!(chain.iter().any(|e| e.name == "Object"));
}

#[test]
fn test_is_subclass_of_same_class() {
    let r = registry_with(&["Node"]);
    assert!(r.is_subclass_of("Node", "Node"));
}

#[test]
fn test_is_subclass_of_direct_parent() {
    let r = registry_with(&["Node", "Node2D"]);
    assert!(r.is_subclass_of("Node2D", "Node"));
}

#[test]
fn test_is_subclass_of_transitive() {
    let r = registry_with(&["Object", "Node", "Node2D"]);
    assert!(r.is_subclass_of("Node2D", "Object"));
}

#[test]
fn test_is_subclass_of_false_for_reverse_direction() {
    let r = registry_with(&["Node", "Node2D"]);
    assert!(!r.is_subclass_of("Node", "Node2D"));
}

#[test]
fn test_is_subclass_of_false_for_unknown_candidate() {
    let r = registry_with(&["Node"]);
    assert!(!r.is_subclass_of("Unknown", "Node"));
}

#[test]
fn test_is_subclass_of_false_for_unknown_target() {
    let r = registry_with(&["Node"]);
    assert!(!r.is_subclass_of("Node", "Unknown"));
}
