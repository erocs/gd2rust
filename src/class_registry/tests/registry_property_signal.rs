use super::*;

#[test]
fn test_resolve_property_known_returns_some() {
    let r = registry_with(&["Node"]);
    // "name" is a property on every Node in Godot
    assert!(r.resolve_property("Node", "name").is_some());
}

#[test]
fn test_resolve_property_unknown_name_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.resolve_property("Node", "nonexistent_prop_xyz").is_none());
}

#[test]
fn test_resolve_property_unknown_class_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.resolve_property("FakeClass", "name").is_none());
}

#[test]
fn test_resolve_property_walks_inheritance_chain() {
    let r = registry_with(&["Node", "Node2D"]);
    // Node2D inherits Node's properties
    assert!(r.resolve_property("Node2D", "name").is_some());
}

#[test]
fn test_resolve_signal_known_returns_some() {
    let r = registry_with(&["Node"]);
    // "tree_entered" is a signal defined on Node
    assert!(r.resolve_signal("Node", "tree_entered").is_some());
}

#[test]
fn test_resolve_signal_unknown_name_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.resolve_signal("Node", "nonexistent_signal_xyz").is_none());
}

#[test]
fn test_resolve_signal_unknown_class_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.resolve_signal("FakeClass", "tree_entered").is_none());
}

#[test]
fn test_resolve_signal_returns_correct_name() {
    let r = registry_with(&["Node"]);
    let sig = r.resolve_signal("Node", "tree_entered").unwrap();
    assert_eq!(sig.name, "tree_entered");
}

#[test]
fn test_resolve_signal_walks_inheritance_chain() {
    // tree_entered is defined on Node; Node2D should see it via inheritance
    let r = registry_with(&["Node", "Node2D"]);
    assert!(r.resolve_signal("Node2D", "tree_entered").is_some());
}

#[test]
fn test_builtin_property_readonly_flag() {
    // Node.multiplayer has no setter in extension_api.json → is_readonly = true
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let prop = r.resolve_property("Node", "multiplayer")
        .expect("Node.multiplayer should be in registry");
    assert!(prop.is_readonly, "Node.multiplayer has no setter and should be readonly");
}

#[test]
fn test_builtin_property_writable_flag() {
    // Node.name has a setter in extension_api.json → is_readonly = false
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let prop = r.resolve_property("Node", "name")
        .expect("Node.name should be in registry");
    assert!(!prop.is_readonly, "Node.name has a setter and should not be readonly");
}
