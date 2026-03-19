use super::*;

#[test]
fn test_emit_creates_gdextension_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    assert!(output.gdextension_path.exists());
}

#[test]
fn test_gdextension_manifest_contains_windows_release_x86_64_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(
        manifest.contains("windows.release.x86_64"),
        "manifest should contain 'windows.release.x86_64', got: {:?}",
        manifest
    );
}

#[test]
fn test_gdextension_manifest_contains_linux_x86_64_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(
        manifest.contains("linux") && manifest.contains("x86_64"),
        "manifest should contain 'linux' and 'x86_64', got: {:?}",
        manifest
    );
}

#[test]
fn test_gdextension_manifest_contains_godot_version() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    // Manifest should contain at least the major.minor version
    assert!(manifest.contains("4.6"), "manifest should contain compatibility version 4.6");
}

#[test]
fn test_gdextension_manifest_uses_custom_platforms_when_provided() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    config.platforms = vec![Platform {
        os: "web".into(),
        arch: "wasm32".into(),
        build: "release".into(),
        lib_path: "res://bin/my_game.wasm".into(),
    }];
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(
        manifest.contains("web") || manifest.contains("wasm32"),
        "manifest should contain 'web' or 'wasm32' for custom platform, got: {:?}",
        manifest
    );
}

#[test]
fn test_gdextension_manifest_custom_platforms_not_native_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    config.platforms = vec![Platform {
        os: "web".into(),
        arch: "wasm32".into(),
        build: "release".into(),
        lib_path: "res://bin/my_game.wasm".into(),
    }];
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    // Should NOT contain windows (native default) since custom platforms were provided
    assert!(
        !manifest.contains("windows.release.x86_64"),
        "manifest should not contain 'windows.release.x86_64' when custom platforms are set, got: {:?}",
        manifest
    );
}

#[test]
fn test_gdextension_manifest_empty_platforms_uses_native_defaults() {
    let dir = tempfile::tempdir().unwrap();
    // for_test already gives empty platforms → should fall back to native_defaults
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
    assert!(config.platforms.is_empty());
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(
        manifest.contains("windows"),
        "manifest should contain 'windows' when falling back to native defaults, got: {:?}",
        manifest
    );
}

#[test]
fn test_gdextension_manifest_uses_major_minor_of_godot_version() {
    let dir = tempfile::tempdir().unwrap();
    let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    let output = emit(vec![], config, "4.7.2").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(manifest.contains("4.7"), "manifest should contain compatibility version 4.7");
}

#[test]
fn test_gdextension_manifest_lib_path_is_in_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    config.platforms = vec![Platform {
        os: "linux".into(),
        arch: "x86_64".into(),
        build: "release".into(),
        lib_path: "res://bin/custom_path.so".into(),
    }];
    let output = emit(vec![], config, "4.6.1").unwrap();
    let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
    assert!(
        manifest.contains("custom_path.so"),
        "manifest should contain 'custom_path.so', got: {:?}",
        manifest
    );
}
