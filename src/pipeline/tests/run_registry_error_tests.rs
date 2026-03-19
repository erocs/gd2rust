use super::*;

#[test]
fn test_unknown_base_returns_err() {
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
fn test_registry_error_does_not_write_files() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap_err();
    assert!(
        dir.path().read_dir().unwrap().next().is_none(),
        "output dir must be empty after registry failure"
    );
}

#[test]
fn test_registry_error_returns_at_least_one_diagnostic() {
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
fn test_registry_error_diagnostics_are_error_level() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let errors = rust_gdext_pipeline().run(config).unwrap_err();
    assert!(
        errors.iter().all(|d| d.is_error()),
        "all returned diagnostics must have error level"
    );
}

#[test]
fn test_registry_error_message_mentions_unknown_base() {
    // The diagnostic message should contain some indication of the problem
    // (class name or base name).
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let errors = rust_gdext_pipeline().run(config).unwrap_err();
    let messages: String = errors.iter().map(|d| d.message.as_str()).collect::<Vec<_>>().join(" ");
    // Should mention either the unknown base name or the class
    assert!(
        messages.contains("SomeNonexistentBase")
            || messages.contains("UnknownBaseClass")
            || messages.contains("unknown"),
        "error message should mention the problematic base or class; got: {messages}"
    );
}
