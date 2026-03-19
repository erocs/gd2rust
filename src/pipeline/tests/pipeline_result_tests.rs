use super::*;

fn run_enemy() -> (tempfile::TempDir, PipelineResult) {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    (dir, result)
}

#[test]
fn test_pipeline_result_emit_output_field_accessible() {
    let (_dir, result) = run_enemy();
    let _ = &result.emit_output;
}

#[test]
fn test_pipeline_result_warnings_field_accessible() {
    let (_dir, result) = run_enemy();
    let _ = &result.warnings;
}

#[test]
fn test_pipeline_result_is_debug() {
    let (_dir, result) = run_enemy();
    let s = format!("{result:?}");
    assert!(!s.is_empty());
}

#[test]
fn test_pipeline_result_emit_output_project_dir_exists() {
    let (_dir, result) = run_enemy();
    assert!(result.emit_output.project_dir.exists());
}

#[test]
fn test_pipeline_result_emit_output_build_file_path_exists() {
    let (_dir, result) = run_enemy();
    assert!(result.emit_output.build_file_path.exists());
}

#[test]
fn test_pipeline_result_emit_output_gdextension_path_exists() {
    let (_dir, result) = run_enemy();
    assert!(result.emit_output.gdextension_path.exists());
}

#[test]
fn test_pipeline_result_emit_output_written_files_nonempty() {
    let (_dir, result) = run_enemy();
    assert!(!result.emit_output.written_files.is_empty());
}
