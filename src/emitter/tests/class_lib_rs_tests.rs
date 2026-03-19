use super::*;

#[test]
fn test_emit_creates_class_lib_rs() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "pub struct Player {}")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let lib_rs = dir.path().join("player").join("src").join("lib.rs");
    assert!(lib_rs.exists());
}

#[test]
fn test_emit_class_lib_rs_contains_source() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "pub struct Player {}")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let lib_rs = dir.path().join("player").join("src").join("lib.rs");
    let content = std::fs::read_to_string(&lib_rs).unwrap();
    assert!(
        content.contains("pub struct Player {}"),
        "lib.rs should contain the source body, got: {:?}",
        content
    );
}

#[test]
fn test_emit_class_lib_rs_contains_imports_before_source() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source_with_imports("Enemy", "pub struct Enemy {}", vec!["use godot::prelude::*;"])];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let lib_rs = dir.path().join("enemy").join("src").join("lib.rs");
    let content = std::fs::read_to_string(&lib_rs).unwrap();
    assert!(
        content.contains("use godot::prelude::*;"),
        "lib.rs should contain the import, got: {:?}",
        content
    );
    assert!(
        content.contains("pub struct Enemy {}"),
        "lib.rs should contain the source body, got: {:?}",
        content
    );
    // imports come before source body
    let import_pos = content.find("use godot::prelude::*;").unwrap();
    let source_pos = content.find("pub struct Enemy {}").unwrap();
    assert!(import_pos < source_pos, "imports should precede the source body");
}

#[test]
fn test_emit_class_dir_name_is_lowercased() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("MyBoss", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let lib_rs = dir.path().join("myboss").join("src").join("lib.rs");
    assert!(lib_rs.exists(), "class directory should use lowercased class name");
}

#[test]
fn test_emit_multiple_classes_each_get_lib_rs() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source("Player", "// player"),
        make_source("Enemy", "// enemy"),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    assert!(dir.path().join("player").join("src").join("lib.rs").exists());
    assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
}
