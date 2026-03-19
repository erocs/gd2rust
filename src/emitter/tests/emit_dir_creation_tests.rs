use super::*;

#[test]
fn test_emit_creates_output_dir_if_not_exists() {
    let dir = tempfile::tempdir().unwrap();
    let new_dir = dir.path().join("nonexistent").join("nested");
    assert!(!new_dir.exists());
    let config = EmitterConfig::for_test(new_dir.clone(), "proj");
    emit(vec![], config, "4.6.1").unwrap();
    assert!(new_dir.exists());
}

#[test]
fn test_emit_succeeds_when_output_dir_already_exists() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    // First call creates everything
    emit(vec![], config.clone(), "4.6.1").unwrap();
    // Second call should succeed (overwrite existing files)
    emit(vec![], config, "4.6.1").unwrap();
}

#[test]
fn test_emit_overwrites_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    let sources_v1 = vec![make_source("Player", "// version 1")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources_v1, config.clone(), "4.6.1").unwrap();

    let sources_v2 = vec![make_source("Player", "// version 2")];
    emit(sources_v2, config, "4.6.1").unwrap();

    let lib_rs = dir.path().join("player").join("src").join("lib.rs");
    let content = std::fs::read_to_string(&lib_rs).unwrap();
    assert!(
        content.contains("version 2"),
        "lib.rs should contain 'version 2' after overwrite, got: {:?}",
        content
    );
    assert!(
        !content.contains("version 1"),
        "lib.rs should not contain 'version 1' after overwrite, got: {:?}",
        content
    );
}
