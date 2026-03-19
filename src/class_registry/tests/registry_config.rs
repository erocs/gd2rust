use super::*;

#[test]
fn test_builtin_only_no_source_files() {
    assert!(RegistryConfig::builtin_only().source_files.is_empty());
}

#[test]
fn test_builtin_only_no_extension_apis() {
    assert!(RegistryConfig::builtin_only().extension_apis.is_empty());
}

#[test]
fn test_builtin_only_builtin_db_is_none() {
    // None means "use the embedded default"
    assert!(RegistryConfig::builtin_only().builtin_db.is_none());
}

#[test]
fn test_with_sources_stores_source_files() {
    let files = vec![PathBuf::from("player.gd"), PathBuf::from("enemy.gd")];
    let config = RegistryConfig::with_sources(files.clone());
    assert_eq!(config.source_files, files);
}

#[test]
fn test_with_sources_uses_embedded_db() {
    let config = RegistryConfig::with_sources(vec![PathBuf::from("x.gd")]);
    assert!(config.builtin_db.is_none());
}

#[test]
fn test_with_sources_no_extension_apis() {
    let config = RegistryConfig::with_sources(vec![PathBuf::from("x.gd")]);
    assert!(config.extension_apis.is_empty());
}

#[test]
fn test_config_debug_is_non_empty() {
    let config = RegistryConfig::builtin_only();
    assert!(!format!("{:?}", config).is_empty());
}
