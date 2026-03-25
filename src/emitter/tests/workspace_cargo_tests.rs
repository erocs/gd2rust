use super::*;

#[test]
fn test_emit_creates_workspace_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.6.1").unwrap();
    assert!(output.build_file_path.exists());
}

#[test]
fn test_workspace_cargo_toml_contains_workspace_section() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(vec![], config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("[workspace]"),
        "workspace Cargo.toml should contain '[workspace]', got: {:?}",
        cargo
    );
}

#[test]
fn test_workspace_cargo_toml_contains_class_crate_name() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("player"), "workspace Cargo.toml should list the 'player' member");
}

#[test]
fn test_workspace_cargo_toml_class_name_is_lowercased() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("MyEnemy", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("myenemy"), "class crate name should be lowercased");
}

#[test]
fn test_workspace_cargo_toml_contains_all_class_members() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source("Player", ""),
        make_source("Enemy", ""),
        make_source("GameManager", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("player"));
    assert!(cargo.contains("enemy"));
    assert!(cargo.contains("gamemanager"));
}

#[test]
fn test_workspace_cargo_toml_empty_sources_still_valid() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(vec![], config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("[workspace]"),
        "workspace Cargo.toml with no sources should still contain '[workspace]', got: {:?}",
        cargo
    );
}

// ── Fix O — Crate names must not start with a digit ───────────────────────

#[test]
fn test_crate_name_starting_with_digit_gets_underscore_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("3dCoin", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("_3dcoin"),
        "workspace Cargo.toml must list '_3dcoin' (underscore-prefixed), got:\n{cargo}"
    );
}

#[test]
fn test_crate_name_not_starting_with_digit_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("player"), "non-digit crate name must remain unchanged");
    assert!(!cargo.contains("_player"), "non-digit crate name must NOT get underscore prefix");
}
