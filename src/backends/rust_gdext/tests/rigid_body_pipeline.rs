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

// ── rigid_body_class.gd ──────────────────────────────────────────────────────

#[test]
fn test_rigid_body_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/rigid_body_class.gd");
}

#[test]
fn test_rigid_body_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/rigid_body_class.gd");
    let _lib_rs = find_lib_rs(&result, "rigidbodyclass");
}

#[test]
fn test_rigid_body_class_lib_rs_maps_apply_central_impulse_to_base_mut() {
    // apply_central_impulse modifies physics state — must use self.base_mut()
    let (_dir, result) = run_fixture("tests/fixtures/rigid_body_class.gd");
    let lib_rs = find_lib_rs(&result, "rigidbodyclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("apply_central_impulse"),
        "lib.rs must contain 'apply_central_impulse':\n{content}"
    );
    assert!(
        content.contains("self.base_mut()"),
        "apply_central_impulse must use self.base_mut():\n{content}"
    );
}

#[test]
fn test_rigid_body_class_lib_rs_maps_get_linear_velocity_to_base() {
    // get_linear_velocity is a query — must use self.base()
    let (_dir, result) = run_fixture("tests/fixtures/rigid_body_class.gd");
    let lib_rs = find_lib_rs(&result, "rigidbodyclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("get_linear_velocity"),
        "lib.rs must contain 'get_linear_velocity':\n{content}"
    );
}

#[test]
fn test_rigid_body_class_lib_rs_maps_set_linear_velocity() {
    let (_dir, result) = run_fixture("tests/fixtures/rigid_body_class.gd");
    let lib_rs = find_lib_rs(&result, "rigidbodyclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("set_linear_velocity"),
        "lib.rs must contain 'set_linear_velocity':\n{content}"
    );
}

#[test]
fn test_rigid_body_class_lib_rs_no_fatal_errors() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/rigid_body_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config);
    assert!(result.is_ok(), "rigid_body_class.gd must transpile without fatal errors");
}
