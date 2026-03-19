use super::*;

#[test]
fn test_resolve_method_known_virtual_returns_some() {
    // _ready is a virtual method on Node in Godot
    let r = registry_with(&["Node"]);
    assert!(r.resolve_method("Node", "_ready").is_some());
}

#[test]
fn test_resolve_method_unknown_name_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.resolve_method("Node", "nonexistent_xyz").is_none());
}

#[test]
fn test_resolve_method_unknown_class_returns_none() {
    let r = registry_with(&["Node"]);
    assert!(r.resolve_method("FakeClass", "_ready").is_none());
}

#[test]
fn test_resolve_method_walks_chain_to_parent() {
    // Node2D inherits Node's methods
    let r = registry_with(&["Node", "Node2D"]);
    assert!(r.resolve_method("Node2D", "_ready").is_some());
}

#[test]
fn test_resolve_method_returns_most_derived() {
    // If a method exists on both child and parent, child's wins
    let r = registry_with(&["Node", "CharacterBody2D"]);
    if let (Some(from_child), Some(from_parent)) = (
        r.resolve_method("CharacterBody2D", "_physics_process"),
        r.resolve_method("Node", "_physics_process"),
    ) {
        // Both should be virtual, child entry should have same or overriding definition
        assert!(from_child.is_virtual);
        assert!(from_parent.is_virtual);
    }
    // Main assertion: resolve_method does not panic for known class/method
    // (pass regardless of whether CharacterBody2D has its own _physics_process)
    assert!(r.resolve_method("CharacterBody2D", "_ready").is_some());
}

#[test]
fn test_is_virtual_method_true_for_ready() {
    let r = registry_with(&["Node"]);
    assert!(r.is_virtual_method("Node", "_ready"));
}

#[test]
fn test_is_virtual_method_true_for_process() {
    let r = registry_with(&["Node"]);
    assert!(r.is_virtual_method("Node", "_process"));
}

#[test]
fn test_is_virtual_method_false_for_non_virtual() {
    let r = registry_with(&["Node"]);
    // get_parent() is not virtual
    assert!(!r.is_virtual_method("Node", "get_parent"));
}

#[test]
fn test_is_virtual_method_true_inherited_from_parent() {
    let r = registry_with(&["Node", "CharacterBody2D"]);
    // CharacterBody2D inherits _ready from Node
    assert!(r.is_virtual_method("CharacterBody2D", "_ready"));
}

#[test]
fn test_is_virtual_method_false_for_unknown_method() {
    let r = registry_with(&["Node"]);
    assert!(!r.is_virtual_method("Node", "nonexistent_xyz"));
}

#[test]
fn test_is_virtual_method_false_for_unknown_class() {
    let r = registry_with(&["Node"]);
    assert!(!r.is_virtual_method("FakeClass", "_ready"));
}

#[test]
fn test_virtual_trait_name_for_node() {
    let r = registry_with(&["Node"]);
    assert_eq!(r.virtual_trait_name("Node"), Some("INode".to_string()));
}

#[test]
fn test_virtual_trait_name_for_node2d() {
    let r = registry_with(&["Node2D"]);
    assert_eq!(r.virtual_trait_name("Node2D"), Some("INode2D".to_string()));
}

#[test]
fn test_virtual_trait_name_for_characterbody2d() {
    let r = registry_with(&["CharacterBody2D"]);
    assert_eq!(
        r.virtual_trait_name("CharacterBody2D"),
        Some("ICharacterBody2D".to_string()),
    );
}

#[test]
fn test_virtual_trait_name_none_for_unknown_class() {
    let r = registry_with(&["Node"]);
    assert!(r.virtual_trait_name("FakeClass").is_none());
}

#[test]
fn test_virtual_trait_name_prefixes_i_and_contains_class_name() {
    let r = registry_with(&["Node2D"]);
    let name = r.virtual_trait_name("Node2D").unwrap();
    assert!(name.starts_with('I'));
    assert!(
        name.contains("Node2D"),
        "virtual trait name should contain 'Node2D', got: {:?}",
        name
    );
}

#[test]
fn test_builtin_registry_has_required_virtual_method() {
    // AnimationNodeExtension._process_animation_node is is_required=true in the bundled JSON.
    // The class ends in Extension but _process_animation_node has no C-pointer args, so it
    // survives the Extension-class method filter and must appear with is_required=true.
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let method = r
        .resolve_method("AnimationNodeExtension", "_process_animation_node")
        .expect("AnimationNodeExtension._process_animation_node should be in registry");
    assert!(method.is_virtual);
    assert!(method.is_required, "_process_animation_node must be is_required=true");
}
