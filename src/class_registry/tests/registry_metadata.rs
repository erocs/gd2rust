use super::*;

#[test]
fn test_godot_version_is_non_empty() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(!r.godot_version().is_empty());
}

#[test]
fn test_godot_version_contains_dot() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(r.godot_version().contains('.'));
}

#[test]
fn test_godot_version_matches_bundled_db() {
    // The bundled extension_api.json is for Godot 4.6.1
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert_eq!(r.godot_version(), "4.6.1");
}

#[test]
fn test_godot_version_starts_with_4() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(r.godot_version().starts_with('4'));
}
