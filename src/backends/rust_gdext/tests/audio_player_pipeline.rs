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

// ── audio_player_class.gd ────────────────────────────────────────────────────

#[test]
fn test_audio_player_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/audio_player_class.gd");
}

#[test]
fn test_audio_player_class_lib_rs_exists() {
    let (_dir, result) = run_fixture("tests/fixtures/audio_player_class.gd");
    let _lib_rs = find_lib_rs(&result, "audioplayerclass");
}

#[test]
fn test_audio_player_class_lib_rs_maps_play_via_base_accessor() {
    // play() on self must go through a base accessor (self.base_mut() or {self}),
    // not emitted as a plain verbatim self.play() call
    let (_dir, result) = run_fixture("tests/fixtures/audio_player_class.gd");
    let lib_rs = find_lib_rs(&result, "audioplayerclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("self.base_mut().play()") || content.contains("{self}.play()"),
        "play() must use a base accessor, not plain self.play():\n{content}"
    );
}

#[test]
fn test_audio_player_class_lib_rs_maps_set_volume_db_via_base_accessor() {
    // set_volume_db() must use a base accessor — not plain verbatim self.set_volume_db()
    let (_dir, result) = run_fixture("tests/fixtures/audio_player_class.gd");
    let lib_rs = find_lib_rs(&result, "audioplayerclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("self.base_mut().set_volume_db") || content.contains("{self}.set_volume_db"),
        "set_volume_db() must use base accessor:\n{content}"
    );
}

#[test]
fn test_audio_player_class_lib_rs_no_fatal_errors() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/audio_player_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config);
    assert!(result.is_ok(), "audio_player_class.gd must transpile without fatal errors");
}
