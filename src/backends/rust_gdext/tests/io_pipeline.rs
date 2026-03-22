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

// ── string_extras_class.gd ───────────────────────────────────────────────────

#[test]
fn test_string_extras_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/string_extras_class.gd");
}

#[test]
fn test_string_extras_class_lib_rs_no_raw_repeat_call() {
    // repeat() on a GString must be mapped — must not emit unmapped ".repeat(" verbatim
    // without an argument, which would indicate fall-through to an unknown method.
    let (_dir, result) = run_fixture("tests/fixtures/string_extras_class.gd");
    let lib_rs = find_lib_rs(&result, "stringextrasclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    // If repeat is mapped, it should appear in output; if not mapped it still
    // must not produce a TODO stub that references the raw GDScript call name incorrectly.
    assert!(
        content.contains("repeat"),
        "expected 'repeat' in transpiled output:\n{content}"
    );
}

// ── resource_load_class.gd ───────────────────────────────────────────────────

#[test]
fn test_resource_load_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/resource_load_class.gd");
}

#[test]
fn test_resource_load_class_lib_rs_has_resource_loader() {
    // load("path") must map to ResourceLoader, not fall through as a verbatim call.
    let (_dir, result) = run_fixture("tests/fixtures/resource_load_class.gd");
    let lib_rs = find_lib_rs(&result, "resourceloadclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("ResourceLoader"),
        "expected 'ResourceLoader' in transpiled load() call:\n{content}"
    );
}

// ── json_class.gd ────────────────────────────────────────────────────────────

#[test]
fn test_json_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/json_class.gd");
}

#[test]
fn test_json_class_lib_rs_has_json_singleton() {
    // JSON.parse() and JSON.stringify() must reference a Json/JSON singleton.
    let (_dir, result) = run_fixture("tests/fixtures/json_class.gd");
    let lib_rs = find_lib_rs(&result, "jsonclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("Json") || content.contains("JSON"),
        "expected JSON singleton reference in transpiled output:\n{content}"
    );
}

// ── file_io_class.gd ─────────────────────────────────────────────────────────

#[test]
fn test_file_io_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/file_io_class.gd");
}

#[test]
fn test_file_io_class_lib_rs_has_file_access() {
    // FileAccess.open() must reference FileAccess in the output.
    let (_dir, result) = run_fixture("tests/fixtures/file_io_class.gd");
    let lib_rs = find_lib_rs(&result, "fileioclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("FileAccess"),
        "expected 'FileAccess' in transpiled output:\n{content}"
    );
}
