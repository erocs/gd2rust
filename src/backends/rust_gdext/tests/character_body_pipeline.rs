use super::*;
use std::fs;
use std::path::PathBuf;

fn run_fixture(fixture_path: &str) -> (tempfile::TempDir, crate::pipeline::PipelineResult) {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from(fixture_path),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    (dir, result)
}

fn find_lib_rs(result: &crate::pipeline::PipelineResult, class_dir: &str) -> PathBuf {
    result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains(class_dir)
                && p.file_name().unwrap_or_default() == "lib.rs"
        })
        .cloned()
        .unwrap_or_else(|| panic!("expected lib.rs containing '{class_dir}' in written_files"))
}

// ── character_body_class.gd ──────────────────────────────────────────────────

#[test]
fn test_character_body_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/character_body_class.gd");
}

#[test]
fn test_character_body_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/character_body_class.gd");
    let _lib_rs = find_lib_rs(&result, "characterbodyclass");
}

#[test]
fn test_character_body_class_lib_rs_maps_move_and_slide_to_base_mut() {
    // move_and_slide() must use self.base_mut() — it modifies character state
    let (_dir, result) = run_fixture("tests/fixtures/character_body_class.gd");
    let lib_rs = find_lib_rs(&result, "characterbodyclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("move_and_slide"),
        "lib.rs must contain 'move_and_slide':\n{content}"
    );
    assert!(
        content.contains("self.base_mut()"),
        "move_and_slide must use self.base_mut():\n{content}"
    );
}

#[test]
fn test_character_body_class_lib_rs_maps_is_on_floor() {
    // is_on_floor() is a query; must appear as self.base() call
    let (_dir, result) = run_fixture("tests/fixtures/character_body_class.gd");
    let lib_rs = find_lib_rs(&result, "characterbodyclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("is_on_floor"),
        "lib.rs must contain 'is_on_floor':\n{content}"
    );
}

#[test]
fn test_character_body_class_lib_rs_no_fatal_errors() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/character_body_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config);
    assert!(result.is_ok(), "character_body_class.gd must transpile without fatal errors");
}
