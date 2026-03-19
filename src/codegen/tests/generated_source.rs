use super::*;

#[test]
fn test_generated_source_fields_accessible() {
    let gs = GeneratedSource {
        class_name: "Player".to_string(),
        source: "pub struct Player {}".to_string(),
        imports: vec!["use godot::prelude::*;".to_string()],
        crate_deps: vec!["Enemy".to_string()],
        external_crate_deps: vec![],
    };
    assert_eq!(gs.class_name, "Player");
    assert_eq!(gs.source, "pub struct Player {}");
    assert_eq!(gs.imports, vec!["use godot::prelude::*;"]);
    assert_eq!(gs.crate_deps, vec!["Enemy"]);
}

#[test]
fn test_generated_source_debug_is_non_empty() {
    let gs = GeneratedSource {
        class_name: "Player".to_string(),
        source: "".to_string(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    assert!(!format!("{gs:?}").is_empty());
}

#[test]
fn test_generated_source_clone() {
    let gs = GeneratedSource {
        class_name: "Player".to_string(),
        source: "src".to_string(),
        imports: vec!["use foo;".to_string()],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    assert_eq!(gs.clone(), gs);
}

#[test]
fn test_generated_source_partial_eq_same() {
    let a = GeneratedSource {
        class_name: "X".to_string(),
        source: "s".to_string(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    let b = a.clone();
    assert_eq!(a, b);
}

#[test]
fn test_generated_source_partial_eq_different_class_name() {
    let a = GeneratedSource {
        class_name: "A".to_string(),
        source: "s".to_string(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    let b = GeneratedSource {
        class_name: "B".to_string(),
        source: "s".to_string(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    assert_ne!(a, b);
}

#[test]
fn test_into_full_source_no_imports_returns_source() {
    let gs = GeneratedSource {
        class_name: "Player".to_string(),
        source: "pub struct Player {}".to_string(),
        imports: vec![],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    let full = gs.into_full_source();
    assert!(
        full.contains("pub struct Player {}"),
        "expected 'pub struct Player {{}}' in source:\n{}", full
    );
}

#[test]
fn test_into_full_source_prepends_imports_before_source() {
    let gs = GeneratedSource {
        class_name: "Player".to_string(),
        source: "pub struct Player {}".to_string(),
        imports: vec!["use godot::prelude::*;".to_string()],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    let full = gs.into_full_source();
    let import_pos = full.find("use godot::prelude::*;").unwrap();
    let source_pos = full.find("pub struct Player {}").unwrap();
    assert!(import_pos < source_pos, "imports must appear before source body");
}

#[test]
fn test_into_full_source_multiple_imports_all_present() {
    let gs = GeneratedSource {
        class_name: "Player".to_string(),
        source: "fn foo() {}".to_string(),
        imports: vec![
            "use godot::prelude::*;".to_string(),
            "use rand;".to_string(),
        ],
        crate_deps: vec![],
        external_crate_deps: vec![],
    };
    let full = gs.into_full_source();
    assert!(
        full.contains("use godot::prelude::*;"),
        "expected 'use godot::prelude::*;' in source:\n{}", full
    );
    assert!(
        full.contains("use rand;"),
        "expected 'use rand;' in source:\n{}", full
    );
    assert!(
        full.contains("fn foo() {}"),
        "expected 'fn foo() {{}}' in source:\n{}", full
    );
}

#[test]
fn test_crate_deps_empty_by_default_when_no_user_refs() {
    let gs = full_pipeline("extends Node\nvar speed: float\n");
    assert!(gs.crate_deps.is_empty());
}
