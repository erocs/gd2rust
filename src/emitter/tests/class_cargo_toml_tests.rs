use super::*;

#[test]
fn test_emit_creates_class_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = dir.path().join("player").join("Cargo.toml");
    assert!(cargo.exists());
}

#[test]
fn test_class_cargo_toml_has_package_section() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("[package]"),
        "class Cargo.toml should contain '[package]', got: {:?}",
        cargo
    );
}

#[test]
fn test_class_cargo_toml_name_is_lowercased_class_name() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("player"),
        "class Cargo.toml should contain the lowercased class name 'player', got: {:?}",
        cargo
    );
}

#[test]
fn test_class_cargo_toml_includes_godot_dependency() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(cargo.contains("godot"), "class Cargo.toml should depend on godot (gdext)");
}

#[test]
fn test_class_cargo_toml_crate_dep_present_as_path_dep() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source_with_deps("Player", "", vec!["Enemy"]),
        make_source("Enemy", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(cargo.contains("enemy"), "crate_dep 'Enemy' should appear as 'enemy' in Cargo.toml");
    assert!(cargo.contains("path ="), "crate_dep should be a path dependency");
}

#[test]
fn test_class_cargo_toml_crate_dep_path_points_to_sibling() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source_with_deps("Player", "", vec!["Enemy"]),
        make_source("Enemy", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    // Path should navigate to a sibling crate directory
    assert!(
        cargo.contains("../enemy") || cargo.contains("../Enemy"),
        "crate_dep path should point to sibling directory '../enemy' or '../Enemy', got: {:?}",
        cargo
    );
}

#[test]
fn test_class_cargo_toml_no_crate_dep_if_none() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    // Should succeed without any extra deps
    let cargo = dir.path().join("player").join("Cargo.toml");
    assert!(cargo.exists());
}

#[test]
fn test_class_cargo_toml_multiple_crate_deps() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source_with_deps("Player", "", vec!["Enemy", "GameManager"]),
        make_source("Enemy", ""),
        make_source("GameManager", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(cargo.contains("enemy"));
    assert!(cargo.contains("gamemanager"));
}

#[test]
fn test_gdext_coroutines_dep_emitted_as_version_not_path() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source_with_external_deps("Player", "", vec![("gdext_coroutines", "0.1")]),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("gdext_coroutines = \"0.1\""),
        "external dep must be emitted as version string, not path; got:\n{cargo}"
    );
    assert!(
        !cargo.contains("gdext_coroutines = { path"),
        "external dep must NOT be emitted as path dep; got:\n{cargo}"
    );
}

#[test]
fn test_non_coroutine_class_no_gdext_coroutines_in_cargo() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "")];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    assert!(
        !cargo.contains("gdext_coroutines"),
        "non-coroutine class Cargo.toml must not contain gdext_coroutines; got:\n{cargo}"
    );
}

#[test]
fn test_depended_upon_crate_has_cdylib_and_rlib() {
    // A crate that is a dependency of another must be compiled as both cdylib
    // (for Godot to load) and rlib (so Rust can `use` its types).
    // Without rlib, `use enemy::Enemy;` fails at compile time.
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![
        make_source_with_deps("Player", "", vec!["Enemy"]),
        make_source("Enemy", ""),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("enemy").join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("\"rlib\""),
        "crate used as a dependency must include rlib in crate-type; got:\n{cargo}"
    );
}

#[test]
fn test_gdext_coroutines_dep_appears_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    // Even if ext_deps has duplicates, emitter must deduplicate
    let sources = vec![
        make_source_with_external_deps("Player", "", vec![
            ("gdext_coroutines", "0.1"),
            ("gdext_coroutines", "0.1"),
        ]),
    ];
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    emit(sources, config, "4.6.1").unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
    let count = cargo.matches("gdext_coroutines").count();
    assert_eq!(
        count, 1,
        "gdext_coroutines must appear exactly once in Cargo.toml; got {count}:\n{cargo}"
    );
}
