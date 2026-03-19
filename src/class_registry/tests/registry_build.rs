use super::*;

#[test]
fn test_builtin_only_builds_ok() {
    assert!(ClassRegistry::build(RegistryConfig::builtin_only()).is_ok());
}

#[test]
fn test_builtin_registry_contains_node() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(r.is_known("Node"));
}

#[test]
fn test_builtin_registry_contains_object() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    assert!(r.is_known("Object"));
}

#[test]
fn test_builtin_registry_contains_input_as_singleton() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let entry = r.get("Input").expect("Input should be in registry");
    assert!(entry.is_singleton, "Input should be a singleton");
}

#[test]
fn test_builtin_registry_node_is_not_singleton() {
    let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let entry = r.get("Node").expect("Node should be in registry");
    assert!(!entry.is_singleton);
}

#[test]
fn test_build_error_on_nonexistent_source_file() {
    // A nonexistent .gd file should produce ScanFailed
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/nonexistent_file_xyz.gd"),
    ]);
    let result = ClassRegistry::build(config);
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|e| matches!(e, RegistryError::ScanFailed { .. })));
}

#[test]
fn test_build_error_unknown_base() {
    // tests/fixtures/errors/unknown_base.gd extends a class that doesn't exist
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
    ]);
    let result = ClassRegistry::build(config);
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.iter().any(|e| matches!(e, RegistryError::UnknownBase { .. })));
}

#[test]
fn test_build_error_db_load_failed() {
    // Pointing builtin_db at a nonexistent file should produce DbLoadFailed
    let config = RegistryConfig {
        builtin_db: Some(PathBuf::from("nonexistent_db_xyz.json")),
        extension_apis: vec![],
        source_files: vec![],
    };
    let result = ClassRegistry::build(config);
    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert!(errors.iter().any(|e| matches!(e, RegistryError::DbLoadFailed { .. })));
}
