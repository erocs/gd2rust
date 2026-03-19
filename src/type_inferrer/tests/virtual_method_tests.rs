use super::*;

#[test]
fn test_ready_is_virtual_for_node2d() {
    let result = infer_extends("Node2D", "func _ready():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_virtual);
}

#[test]
fn test_ready_virtual_trait_for_node2d() {
    let result = infer_extends("Node2D", "func _ready():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.virtual_trait.as_deref(), Some("INode2D"));
}

#[test]
fn test_ready_is_virtual_for_node() {
    let result = infer_extends("Node", "func _ready():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_virtual);
}

#[test]
fn test_ready_virtual_trait_for_node() {
    let result = infer_extends("Node", "func _ready():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.virtual_trait.as_deref(), Some("INode"));
}

#[test]
fn test_process_is_virtual_for_node() {
    let result = infer_extends("Node", "func _process(delta: float):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_virtual);
}

#[test]
fn test_process_virtual_trait_for_node() {
    let result = infer_extends("Node", "func _process(delta: float):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.virtual_trait.as_deref(), Some("INode"));
}

#[test]
fn test_physics_process_is_virtual_for_character_body_2d() {
    let result = infer_extends(
        "CharacterBody2D",
        "func _physics_process(delta: float):\n    pass\n",
    );
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_virtual);
}

#[test]
fn test_physics_process_virtual_trait_for_character_body_2d() {
    let result = infer_extends(
        "CharacterBody2D",
        "func _physics_process(delta: float):\n    pass\n",
    );
    let f = result.file.items[0].as_func().unwrap();
    assert_eq!(f.virtual_trait.as_deref(), Some("ICharacterBody2D"));
}

#[test]
fn test_non_virtual_method_not_flagged() {
    let result = infer_extends("Node2D", "func my_helper():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(!f.is_virtual);
}

#[test]
fn test_non_virtual_method_no_trait() {
    let result = infer_extends("Node2D", "func my_helper():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.virtual_trait.is_none());
}

#[test]
fn test_no_extends_ready_not_virtual() {
    // Without extends, no base class — _ready is not virtual
    let result = infer_str("func _ready():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(!f.is_virtual);
}

#[test]
fn test_no_extends_ready_no_trait() {
    let result = infer_str("func _ready():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.virtual_trait.is_none());
}

#[test]
fn test_is_virtual_field_always_set() {
    // is_virtual is a bool (not Option<bool>) — must be set after infer
    let result = infer_str("func foo():\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    let _ = f.is_virtual; // compile-time proof field exists and is accessible
}

#[test]
fn test_input_is_virtual_for_node() {
    let result = infer_extends("Node", "func _input(event):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_virtual);
}
