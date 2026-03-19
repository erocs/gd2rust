use super::*;

#[test]
fn test_transpile_files_not_in_registry_silently_ignored() {
    // A path listed in transpile_files that was NOT included in
    // registry_config.source_files must be silently skipped — the pipeline
    // must still succeed and must not produce an error or warning for it.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        // This path is not in registry_config.source_files
        transpile_files: vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/nonexistent_file.gd"),
        ],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config);
    assert!(
        result.is_ok(),
        "out-of-registry transpile_files entry must be silently ignored, not an error"
    );
    // The known file must still be emitted
    assert!(
        dir.path().join("enemy").join("src").join("lib.rs").exists(),
        "enemy must still be emitted when the other transpile_files entry is ignored"
    );
}
