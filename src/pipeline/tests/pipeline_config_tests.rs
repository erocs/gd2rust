use super::*;

#[test]
fn test_pipeline_config_fields_are_public() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::builtin_only(),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let _ = &config.registry_config;
    let _ = &config.transpile_files;
    let _ = &config.emitter_config;
}

#[test]
fn test_pipeline_config_is_debug() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::builtin_only(),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let s = format!("{config:?}");
    assert!(!s.is_empty());
}

#[test]
fn test_transpile_all_sets_transpile_files_to_source_files() {
    let files = vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
        PathBuf::from("tests/fixtures/some_user_class.gd"),
    ];
    let dir = tempfile::tempdir().unwrap();
    let registry_config = RegistryConfig::with_sources(files.clone());
    let emitter_config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let config = PipelineConfig::transpile_all(registry_config, emitter_config);
    assert_eq!(config.transpile_files, files);
}

#[test]
fn test_transpile_all_single_file() {
    let files = vec![PathBuf::from("tests/fixtures/enemy.gd")];
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig::transpile_all(
        RegistryConfig::with_sources(files.clone()),
        EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    );
    assert_eq!(config.transpile_files.len(), 1);
    assert!(config.transpile_files[0].ends_with("enemy.gd"));
}

#[test]
fn test_transpile_all_empty_sources() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig::transpile_all(
        RegistryConfig::with_sources(vec![]),
        EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    );
    assert!(config.transpile_files.is_empty());
}

#[test]
fn test_transpile_files_mutably_settable() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = PipelineConfig {
        registry_config: RegistryConfig::builtin_only(),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    config.transpile_files.push(PathBuf::from("tests/fixtures/enemy.gd"));
    assert_eq!(config.transpile_files.len(), 1);
}
