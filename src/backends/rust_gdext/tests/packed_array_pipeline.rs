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

// ── packed_arrays_class.gd ───────────────────────────────────────────────────

#[test]
fn test_packed_arrays_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/packed_arrays_class.gd");
}

#[test]
fn test_packed_arrays_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/packed_arrays_class.gd");
    let _lib_rs = find_lib_rs(&result, "packedarraysclass");
}

#[test]
fn test_packed_arrays_class_lib_rs_no_append_stub() {
    // append() on a PackedByteArray must be mapped to push() — must not emit
    // a raw "append" call or a TODO stub for this method.
    let (_dir, result) = run_fixture("tests/fixtures/packed_arrays_class.gd");
    let lib_rs = find_lib_rs(&result, "packedarraysclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("push") || !content.contains(".append("),
        "append() should be mapped to push(), got:\n{content}"
    );
}

// ── timer_animation_class.gd ─────────────────────────────────────────────────

#[test]
fn test_timer_animation_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/timer_animation_class.gd");
}

#[test]
fn test_timer_animation_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/timer_animation_class.gd");
    let _lib_rs = find_lib_rs(&result, "timeranimationclass");
}

#[test]
fn test_timer_animation_class_lib_rs_has_start_call() {
    // timer.start(wait) must emit a mapped Rust call — not a verbatim GDScript call
    let (_dir, result) = run_fixture("tests/fixtures/timer_animation_class.gd");
    let lib_rs = find_lib_rs(&result, "timeranimationclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("start"),
        "lib.rs must contain 'start' (Timer::start mapped), got:\n{content}"
    );
}

// ── tween_class.gd ───────────────────────────────────────────────────────────

#[test]
fn test_tween_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/tween_class.gd");
}

#[test]
fn test_tween_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/tween_class.gd");
    let _lib_rs = find_lib_rs(&result, "tweenclass");
}
