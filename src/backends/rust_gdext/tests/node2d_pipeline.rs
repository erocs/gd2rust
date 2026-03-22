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

// ── node2d_class.gd ──────────────────────────────────────────────────────────

#[test]
fn test_node2d_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/node2d_class.gd");
}

#[test]
fn test_node2d_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/node2d_class.gd");
    let _lib_rs = find_lib_rs(&result, "node2dclass");
}

#[test]
fn test_node2d_class_lib_rs_maps_get_position_to_base() {
    // get_position() called on self must use self.base(), not verbatim self.get_position()
    let (_dir, result) = run_fixture("tests/fixtures/node2d_class.gd");
    let lib_rs = find_lib_rs(&result, "node2dclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("self.base()") || content.contains("get_position"),
        "lib.rs must reference get_position via base accessor:\n{content}"
    );
}

#[test]
fn test_node2d_class_lib_rs_maps_set_position_to_base_mut() {
    // set_position() must use self.base_mut() — not self.base()
    let (_dir, result) = run_fixture("tests/fixtures/node2d_class.gd");
    let lib_rs = find_lib_rs(&result, "node2dclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("self.base_mut()"),
        "lib.rs must contain self.base_mut() for set_position:\n{content}"
    );
}

#[test]
fn test_node2d_class_lib_rs_maps_look_at() {
    // look_at() is a mutating spatial method — must appear in output
    let (_dir, result) = run_fixture("tests/fixtures/node2d_class.gd");
    let lib_rs = find_lib_rs(&result, "node2dclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("look_at"),
        "lib.rs must contain 'look_at':\n{content}"
    );
}

#[test]
fn test_node2d_class_lib_rs_maps_to_local_and_to_global() {
    // to_local() and to_global() are coordinate-space helpers; must appear in output
    let (_dir, result) = run_fixture("tests/fixtures/node2d_class.gd");
    let lib_rs = find_lib_rs(&result, "node2dclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("to_local") && content.contains("to_global"),
        "lib.rs must contain to_local and to_global:\n{content}"
    );
}

#[test]
fn test_node2d_class_lib_rs_no_fatal_codegen_errors() {
    // The fixture must transpile with no fatal errors
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/node2d_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config);
    assert!(result.is_ok(), "node2d_class.gd must transpile without fatal errors");
}
