use super::*;

#[test]
fn test_inner_class_name() {
    let ic = first_inner_class("class Bullet:\n    var speed: float\n");
    assert_eq!(ic.name.value, "Bullet");
}

#[test]
fn test_inner_class_no_extends() {
    let ic = first_inner_class("class Data:\n    var x: int\n");
    assert!(ic.extends.is_none());
}

#[test]
fn test_inner_class_with_extends() {
    let ic = first_inner_class("class Bullet extends Area2D:\n    var speed: float\n");
    assert_eq!(
        ic.extends.as_ref().map(|s| s.value.as_str()),
        Some("Area2D")
    );
}

#[test]
fn test_inner_class_items() {
    let ic = first_inner_class(
        "class Data:\n    var x: int\n    func get_x() -> int:\n        return self.x\n",
    );
    assert_eq!(ic.items.len(), 2);
}

#[test]
fn test_inner_class_empty_body() {
    let ic = first_inner_class("class Empty:\n    pass\n");
    assert!(ic.items.is_empty());
}
