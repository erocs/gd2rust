use super::*;

#[test]
fn test_empty_transpile_files_transpiles_all_source_files() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
    assert!(dir.path().join("myuserclass").join("src").join("lib.rs").exists());
}

#[test]
fn test_empty_transpile_files_workspace_lists_all_classes() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("enemy"),
        "workspace Cargo.toml must contain 'enemy'; got:\n{cargo}"
    );
    assert!(
        cargo.contains("myuserclass"),
        "workspace Cargo.toml must contain 'myuserclass'; got:\n{cargo}"
    );
}
