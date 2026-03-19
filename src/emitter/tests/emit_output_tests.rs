use super::*;

#[test]
fn test_emit_output_is_debug() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let _ = format!("{output:?}");
}

#[test]
fn test_emit_output_is_clone() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let _cloned = output.clone();
}

#[test]
fn test_emit_output_project_dir_matches_output_dir() {
    let dir = tempfile::tempdir().unwrap();
    let expected = dir.path().to_path_buf();
    let config = EmitterConfig::for_test(expected.clone(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    assert_eq!(output.project_dir, expected);
}

#[test]
fn test_emit_output_gdextension_path_has_correct_name() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let file_name = output.gdextension_path.file_name().unwrap().to_str().unwrap();
    assert_eq!(file_name, "my_game.gdextension");
}

#[test]
fn test_emit_output_gdextension_path_under_output_dir() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    assert!(output.gdextension_path.starts_with(dir.path()));
}

#[test]
fn test_emit_output_build_file_path_is_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let file_name = output.build_file_path.file_name().unwrap().to_str().unwrap();
    assert_eq!(file_name, "Cargo.toml");
}

#[test]
fn test_emit_output_build_file_path_under_output_dir() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    assert!(output.build_file_path.starts_with(dir.path()));
}

#[test]
fn test_emit_output_written_files_contains_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let has_cargo = output.written_files.iter().any(|p| p.ends_with("Cargo.toml"));
    assert!(has_cargo, "written_files should include workspace Cargo.toml");
}

#[test]
fn test_emit_output_written_files_contains_gdextension() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let has_ext = output.written_files.iter().any(|p| {
        p.to_str().unwrap_or("").contains(".gdextension")
    });
    assert!(has_ext, "written_files should include .gdextension manifest");
}

#[test]
fn test_emit_output_written_files_includes_lib_rs() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "// src")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(sources, config, "4.6.1").unwrap();
    let has_lib = output.written_files.iter().any(|p| p.ends_with("lib.rs"));
    assert!(has_lib, "written_files should include the class lib.rs");
}
