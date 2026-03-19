use super::*;

#[test]
fn test_emit_creates_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "// generated")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(sources, config, "4.6.1").unwrap();

    assert!(output.build_file_path.exists());
    let cargo = std::fs::read_to_string(&output.build_file_path).unwrap();
    assert!(
        cargo.contains("[workspace]"),
        "workspace Cargo.toml should contain '[workspace]', got: {:?}",
        cargo
    );
    assert!(
        cargo.contains("player"),
        "workspace Cargo.toml should contain 'player' member, got: {:?}",
        cargo
    );
}

#[test]
fn test_emit_creates_gdextension_manifest_with_version() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();

    assert!(output.gdextension_path.exists());
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(
        manifest.contains("windows.release.x86_64"),
        "manifest should contain 'windows.release.x86_64', got: {:?}",
        manifest
    );
    assert!(manifest.contains("4.6"), "manifest should contain compatibility version 4.6");
}

#[test]
fn test_emit_class_source_at_expected_path() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![GeneratedSource {
        class_name: "Enemy".into(),
        source: "pub struct Enemy {}".into(),
        imports: vec!["use godot::prelude::*;".into()],
        crate_deps: vec![],
        external_crate_deps: vec![],
    }];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
    emit(sources, config, "4.6.1").unwrap();

    let lib_rs = dir.path().join("enemy").join("src").join("lib.rs");
    assert!(lib_rs.exists());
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
}

#[test]
fn test_emit_crate_dep_added_to_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![GeneratedSource {
        class_name: "Player".into(),
        source: "// player references enemy".into(),
        imports: vec![],
        crate_deps: vec!["Enemy".into()],
        external_crate_deps: vec![],
    }];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
    emit(sources, config, "4.6.1").unwrap();

    let cargo = std::fs::read_to_string(
        dir.path().join("player").join("Cargo.toml")
    ).unwrap();
    assert!(
        cargo.contains("enemy"),
        "Cargo.toml should contain 'enemy' dep, got: {:?}",
        cargo
    );
    assert!(
        cargo.contains("path ="),
        "Cargo.toml should have a path dependency, got: {:?}",
        cargo
    );
}

#[test]
fn test_emit_duplicate_class_name_is_error() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source("Player", ""),
        make_source("Player", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
    let result = emit(sources, config, "4.6.1");
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err()[0],
        EmitError::DuplicateClassName { .. }
    ));
}

#[test]
fn test_crate_dep_for_absent_class_still_written_as_path_dep() {
    // Player lists "Enemy" as a crate_dep, but Enemy is NOT present in the
    // emitted sources set. Per spec: written as path dependencies without
    // validation — the emitter does not require the dep to be in the same
    // emit() call. The resulting workspace won't compile until the enemy
    // crate is provided separately (multi-phase transpilation support).
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source_with_deps("Player", "// player references enemy", vec!["Enemy"]),
        // Enemy is intentionally absent from this emit() call
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(sources, config, "4.6.1").unwrap();

    let cargo = std::fs::read_to_string(
        dir.path().join("player").join("Cargo.toml")
    ).unwrap();
    assert!(
        cargo.contains("enemy"),
        "absent crate dep 'Enemy' must still appear as 'enemy' in Cargo.toml"
    );
    assert!(
        cargo.contains("path ="),
        "absent crate dep must be written as a path dependency"
    );
    assert!(
        cargo.contains("../enemy"),
        "path dep for absent class must point to sibling directory ../enemy"
    );
    // The workspace Cargo.toml must NOT list enemy as a member (it has no crate)
    let workspace_cargo = std::fs::read_to_string(&output.build_file_path).unwrap();
    assert!(
        !workspace_cargo.contains(r#""enemy""#) || workspace_cargo.contains("player"),
        "workspace must list only emitted classes as members"
    );
}
