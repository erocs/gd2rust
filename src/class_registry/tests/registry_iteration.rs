use super::*;

#[test]
fn test_class_names_includes_loaded_classes() {
    let r = registry_with(&["Node", "Node2D"]);
    let names: Vec<&str> = r.class_names().collect();
    assert!(names.contains(&"Node"));
    assert!(names.contains(&"Node2D"));
}

#[test]
fn test_class_names_count_is_large_for_builtin_only() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    // Godot 4 has hundreds of built-in classes
    assert!(r.class_names().count() > 100);
}

#[test]
fn test_user_classes_empty_for_builtin_only_registry() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(r.user_classes().next().is_none());
}

#[test]
fn test_class_names_does_not_contain_empty_string() {
    let r = registry_with(&["Node"]);
    assert!(!r.class_names().any(|n| n.is_empty()));
}

#[test]
fn test_user_classes_returns_loaded_user_classes() {
    // tests/fixtures/some_user_class.gd declares `class_name MyUserClass`
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/some_user_class.gd"),
    ]);
    let r = ClassRegistry::build(config).expect("build should succeed");
    let user: Vec<&ClassEntry> = r.user_classes().collect();
    assert!(!user.is_empty(), "registry should contain at least one user class");
    assert!(
        user.iter().any(|e| e.name == "MyUserClass"),
        "MyUserClass should appear in user_classes()"
    );
    let entry = user.iter().find(|e| e.name == "MyUserClass").unwrap();
    assert!(matches!(entry.source, ClassSource::UserDefined { .. }));
}

#[test]
fn test_registry_with_does_not_include_all_builtins() {
    // registry_with should be minimal: far fewer classes than the full builtin registry
    let minimal = registry_with(&["Node"]);
    let full = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let minimal_count = minimal.class_names().count();
    let full_count = full.class_names().count();
    assert!(
        minimal_count < full_count / 2,
        "registry_with(&[\"Node\"]) has {minimal_count} classes; \
         expected much fewer than full builtin count of {full_count}"
    );
}
