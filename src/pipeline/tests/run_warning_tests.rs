use super::*;

#[test]
fn test_unresolvable_type_does_not_error() {
    // A file with an unknown type → Variant fallback warning, not an error.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/unresolvable_type.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    assert!(
        rust_gdext_pipeline().run(config).is_ok(),
        "unresolvable type should produce a warning, not an error"
    );
}

#[test]
fn test_unresolvable_type_surfaced_in_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/unresolvable_type.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(
        !result.warnings.is_empty(),
        "expected at least one warning for unresolvable type"
    );
}

#[test]
fn test_warnings_are_not_error_level() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/unresolvable_type.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(
        result.warnings.iter().all(|d| !d.is_error()),
        "warning-level diagnostics must not have error level"
    );
}

#[test]
fn test_output_is_still_written_despite_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/unresolvable_type.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.emit_output.project_dir.exists());
    assert!(result.emit_output.build_file_path.exists());
}

#[test]
fn test_warnings_field_empty_for_clean_file() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert!(result.warnings.is_empty());
}
