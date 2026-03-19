use super::*;

#[test]
fn test_emit_output_project_dir_matches_config_output_dir() {
    let dir = tempfile::tempdir().unwrap();
    let expected = dir.path().to_path_buf();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(expected.clone(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    assert_eq!(result.emit_output.project_dir, expected);
}

#[test]
fn test_emit_output_gdextension_path_name_matches_project_name() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "my_game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let name = result.emit_output.gdextension_path
        .file_name().unwrap().to_str().unwrap();
    assert_eq!(name, "my_game.gdextension");
}

#[test]
fn test_emit_output_build_file_path_is_workspace_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let name = result.emit_output.build_file_path
        .file_name().unwrap().to_str().unwrap();
    assert_eq!(name, "Cargo.toml");
}

#[test]
fn test_emit_output_all_written_files_exist_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let base = &result.emit_output.project_dir;
    for relative_path in &result.emit_output.written_files {
        let full = base.join(relative_path);
        assert!(
            full.exists(),
            "written file reported but not on disk: {full:?}"
        );
    }
}
