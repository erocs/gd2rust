use super::*;

#[test]
fn test_file_empty_no_class_name_no_extends() {
    let f = File { span: sp(), class_name: None, extends: None, items: vec![], is_tool: false, is_abstract: false, is_static_unload: false };
    assert!(f.class_name.is_none());
    assert!(f.extends.is_none());
    assert!(f.items.is_empty());
}

#[test]
fn test_file_with_class_name() {
    let f = File {
        span: sp(),
        class_name: Some(spd("MyClass".to_string())),
        extends: None,
        items: vec![],
        is_tool: false,
        is_abstract: false,
        is_static_unload: false,
    };
    assert_eq!(f.class_name.as_ref().unwrap().value, "MyClass");
}

#[test]
fn test_file_with_extends() {
    let f = File {
        span: sp(),
        class_name: None,
        extends: Some(spd("Node2D".to_string())),
        items: vec![],
        is_tool: false,
        is_abstract: false,
        is_static_unload: false,
    };
    assert_eq!(f.extends.as_ref().unwrap().value, "Node2D");
}

#[test]
fn test_file_with_class_name_and_extends() {
    let f = File {
        span: sp(),
        class_name: Some(spd("Player".to_string())),
        extends: Some(spd("CharacterBody2D".to_string())),
        items: vec![],
        is_tool: false,
        is_abstract: false,
        is_static_unload: false,
    };
    assert_eq!(f.class_name.as_ref().unwrap().value, "Player");
    assert_eq!(f.extends.as_ref().unwrap().value, "CharacterBody2D");
}

#[test]
fn test_file_items_populated() {
    let sig = Signal { span: sp(), name: spd("hit".to_string()), params: vec![] };
    let f = File {
        span: sp(),
        class_name: None,
        extends: None,
        items: vec![Item::Signal(sig)],
        is_tool: false,
        is_abstract: false,
        is_static_unload: false,
    };
    assert_eq!(f.items.len(), 1);
}

#[test]
fn test_file_debug_clone_eq() {
    let f = File { span: sp(), class_name: None, extends: None, items: vec![], is_tool: false, is_abstract: false, is_static_unload: false };
    let c = f.clone();
    assert_eq!(f, c);
    let _ = format!("{f:?}");
}

// ── Phase 3 tests ─────────────────────────────────────────────────────────────

#[test]
fn test_file_has_is_tool_field() {
    // is_tool must default to false (non-tool classes are the common case).
    // This test will fail to compile until `pub is_tool: bool` is added to `ast::File`.
    let f = File {
        span: sp(),
        class_name: None,
        extends: None,
        items: vec![],
        is_tool: false,
        is_abstract: false,
        is_static_unload: false,
    };
    assert!(!f.is_tool, "expected is_tool to default to false");
}

#[test]
fn test_file_is_tool_can_be_true() {
    let f = File {
        span: sp(),
        class_name: None,
        extends: None,
        items: vec![],
        is_tool: true,
        is_abstract: false,
        is_static_unload: false,
    };
    assert!(f.is_tool, "expected is_tool to be settable to true");
}
