use super::*;

#[test]
fn test_run_twice_on_same_dir_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let make_config = || PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(make_config()).unwrap();
    rust_gdext_pipeline().run(make_config()).unwrap();
}

#[test]
fn test_second_run_overwrites_first_run_output() {
    let dir = tempfile::tempdir().unwrap();
    let make_config = || PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let r1 = rust_gdext_pipeline().run(make_config()).unwrap();
    let r2 = rust_gdext_pipeline().run(make_config()).unwrap();
    assert_eq!(r1.emit_output.build_file_path, r2.emit_output.build_file_path);
    assert!(r2.emit_output.build_file_path.exists());
}
