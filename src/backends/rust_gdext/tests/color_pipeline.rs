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

// ── color_class.gd ───────────────────────────────────────────────────────────

#[test]
fn test_color_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/color_class.gd");
}

#[test]
fn test_color_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/color_class.gd");
    let _lib_rs = find_lib_rs(&result, "colorclass");
}

#[test]
fn test_color_class_lib_rs_maps_lerp() {
    let (_dir, result) = run_fixture("tests/fixtures/color_class.gd");
    let lib_rs = find_lib_rs(&result, "colorclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    // lerp must appear in output via the Color method dispatch
    assert!(
        content.contains("lerp"),
        "color lerp must appear in lib.rs:\n{content}"
    );
}

#[test]
fn test_color_class_lib_rs_no_fatal_errors() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/color_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config);
    assert!(result.is_ok(), "color_class.gd must transpile without fatal errors");
}
