use super::*;

#[test]
fn test_inner_class_minimal() {
    let ic = InnerClass {
        span: sp(),
        name: spd("Bullet".to_string()),
        extends: None,
        items: vec![],
    };
    assert_eq!(ic.name.value, "Bullet");
    assert!(ic.extends.is_none());
    assert!(ic.items.is_empty());
}

#[test]
fn test_inner_class_with_extends() {
    let ic = InnerClass {
        span: sp(),
        name: spd("Player".to_string()),
        extends: Some(spd("Node2D".to_string())),
        items: vec![],
    };
    assert_eq!(ic.extends.as_ref().unwrap().value, "Node2D");
}

#[test]
fn test_inner_class_with_items() {
    let sig = Signal { span: sp(), name: spd("hit".to_string()), params: vec![] };
    let ic = InnerClass {
        span: sp(),
        name: spd("Enemy".to_string()),
        extends: None,
        items: vec![Item::Signal(sig)],
    };
    assert_eq!(ic.items.len(), 1);
}

#[test]
fn test_inner_class_nested_in_file() {
    let ic = InnerClass {
        span: sp(),
        name: spd("Sub".to_string()),
        extends: None,
        items: vec![],
    };
    let f = File {
        span: sp(),
        class_name: None,
        extends: None,
        items: vec![Item::InnerClass(ic)],
        is_tool: false,
        is_abstract: false,
        is_static_unload: false,
    };
    assert!(f.items[0].as_inner_class().is_some());
}

#[test]
fn test_inner_class_debug_clone_eq() {
    let ic = InnerClass {
        span: sp(),
        name: spd("X".to_string()),
        extends: None,
        items: vec![],
    };
    let c = ic.clone();
    assert_eq!(ic, c);
    let _ = format!("{ic:?}");
}
