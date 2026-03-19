use super::*;

#[test]
fn test_run_ok_for_valid_file() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    assert!(rust_gdext_pipeline().run(config).is_ok());
}

#[test]
fn test_run_creates_output_dir_if_missing() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join("new_subdir");
    assert!(!nested.exists());
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(nested.clone(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(nested.exists());
}

#[test]
fn test_run_writes_workspace_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.emit_output.build_file_path.exists());
    let cargo = std::fs::read_to_string(&result.emit_output.build_file_path).unwrap();
    assert!(
        cargo.contains("[workspace]"),
        "workspace Cargo.toml must contain '[workspace]'; got:\n{cargo}"
    );
}

#[test]
fn test_run_writes_gdextension_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.emit_output.gdextension_path.exists());
    let name = result.emit_output.gdextension_path
        .file_name().unwrap().to_str().unwrap();
    assert_eq!(name, "game.gdextension");
}

#[test]
fn test_run_writes_class_lib_rs() {
    // enemy.gd → class_name Enemy → enemy/src/lib.rs
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
}

#[test]
fn test_run_writes_class_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(dir.path().join("enemy").join("Cargo.toml").exists());
}

#[test]
fn test_run_multiple_files_all_emitted() {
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
fn test_run_clean_file_produces_no_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.warnings.is_empty(), "clean file should produce no warnings");
}

#[test]
fn test_run_workspace_cargo_toml_contains_class_member() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("enemy"), "workspace Cargo.toml should list 'enemy' member");
}
