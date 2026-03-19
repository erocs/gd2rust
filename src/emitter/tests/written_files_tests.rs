use super::*;

#[test]
fn test_emit_output_written_files_are_relative_paths() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(sources, config, "4.6.1").unwrap();
    for path in &output.written_files {
        assert!(
            path.is_relative(),
            "written_files should contain relative paths, got: {:?}",
            path
        );
    }
}

#[test]
fn test_emit_output_written_files_includes_class_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(sources, config, "4.6.1").unwrap();
    let has_class_cargo = output.written_files.iter().any(|p| {
        p.ends_with("Cargo.toml")
            && p.components().count() >= 2
            && p.to_str().map_or(false, |s| s.contains("player"))
    });
    assert!(has_class_cargo, "written_files should include the per-class Cargo.toml");
}
