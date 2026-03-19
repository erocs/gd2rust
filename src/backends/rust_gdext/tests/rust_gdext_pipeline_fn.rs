use super::*;

#[test]
fn test_rust_gdext_pipeline_is_callable() {
    let _p = rust_gdext_pipeline();
}

#[test]
fn test_rust_gdext_pipeline_returns_pipeline_type() {
    // Verify the return type is Pipeline by calling a Pipeline method.
    let p: Pipeline = rust_gdext_pipeline();
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    assert!(p.run(config).is_ok());
}

#[test]
fn test_rust_gdext_pipeline_equivalent_to_pipeline_new() {
    // rust_gdext_pipeline() must behave identically to:
    //   Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
    let dir1 = tempfile::tempdir().unwrap();
    let dir2 = tempfile::tempdir().unwrap();

    let make_config = |dir: &std::path::Path| PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.to_path_buf(), "proj"),
    };

    let manual = Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap));
    let shortcut = rust_gdext_pipeline();

    let r1 = manual.run(make_config(dir1.path())).unwrap();
    let r2 = shortcut.run(make_config(dir2.path())).unwrap();

    assert_eq!(
        r1.emit_output.written_files.len(),
        r2.emit_output.written_files.len(),
        "manual and shortcut pipelines must write the same number of files"
    );
}

#[test]
fn test_rust_gdext_pipeline_run_ok_for_valid_fixture() {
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
fn test_rust_gdext_pipeline_run_creates_output_dir() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join("out");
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
fn test_rust_gdext_pipeline_run_writes_files() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(!result.emit_output.written_files.is_empty());
}

#[test]
fn test_rust_gdext_pipeline_run_produces_workspace_cargo_toml() {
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
}

#[test]
fn test_rust_gdext_pipeline_run_produces_gdextension_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.emit_output.gdextension_path.exists());
}

#[test]
fn test_rust_gdext_pipeline_run_err_for_unknown_base() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    assert!(rust_gdext_pipeline().run(config).is_err());
}

#[test]
fn test_rust_gdext_pipeline_no_warnings_for_clean_file() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(
        result.warnings.is_empty(),
        "expected no warnings for clean fixture, got: {:?}", result.warnings
    );
}
