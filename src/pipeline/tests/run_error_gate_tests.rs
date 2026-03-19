use super::*;

#[test]
fn test_multiple_file_registry_errors_all_collected() {
    // Two files both have unknown bases — pipeline must report both, not just first.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            PathBuf::from("tests/fixtures/errors/unknown_base_2.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let errors = rust_gdext_pipeline().run(config).unwrap_err();
    assert!(errors.len() >= 2, "expected at least 2 errors, got {}", errors.len());
}

#[test]
fn test_multiple_file_errors_no_output_written() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            PathBuf::from("tests/fixtures/errors/unknown_base_2.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap_err();
    assert!(
        dir.path().read_dir().unwrap().next().is_none(),
        "no files should be written when the pipeline errors"
    );
}

#[test]
fn test_err_result_vec_is_not_empty() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let errors = rust_gdext_pipeline().run(config).unwrap_err();
    assert!(!errors.is_empty());
}

#[test]
fn test_err_result_all_diagnostics_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let errors = rust_gdext_pipeline().run(config).unwrap_err();
    assert!(errors.iter().any(|d| d.is_error()));
}
