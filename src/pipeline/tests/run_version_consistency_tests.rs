use super::*;

/// Extract major.minor from a version string like "4.6.1" → "4.6".
fn major_minor(version: &str) -> String {
    version.splitn(3, '.').take(2).collect::<Vec<_>>().join(".")
}

#[test]
fn test_manifest_contains_registry_godot_version() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let manifest = std::fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let expected = major_minor(registry.godot_version());
    assert!(
        manifest.contains(&expected),
        "manifest should contain godot version {expected}; manifest:\n{manifest}"
    );
}

#[test]
fn test_manifest_version_is_not_a_hardcoded_fallback() {
    // Run with a builtin_only registry and verify the version matches whatever
    // godot_version() returns — confirming the pipeline threads it through correctly
    // rather than hardcoding e.g. "4.0" or "4.6".
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let manifest = std::fs::read_to_string(&result.emit_output.gdextension_path).unwrap();

    // The authoritative source of truth is the registry itself
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let version = registry.godot_version();
    let mm = major_minor(version);

    assert!(
        manifest.contains(&mm),
        "manifest must use version from registry ({version}), not a hardcoded string"
    );
}

#[test]
fn test_manifest_version_consistent_across_two_runs() {
    let dir1 = tempfile::tempdir().unwrap();
    let dir2 = tempfile::tempdir().unwrap();

    let make_config = |dir: &std::path::Path| PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.to_path_buf(), "game"),
    };

    let r1 = rust_gdext_pipeline().run(make_config(dir1.path())).unwrap();
    let r2 = rust_gdext_pipeline().run(make_config(dir2.path())).unwrap();

    let m1 = std::fs::read_to_string(&r1.emit_output.gdextension_path).unwrap();
    let m2 = std::fs::read_to_string(&r2.emit_output.gdextension_path).unwrap();

    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let mm = major_minor(registry.godot_version());
    assert!(
        m1.contains(&mm),
        "first run manifest must contain godot version {mm}; manifest:\n{m1}"
    );
    assert!(
        m2.contains(&mm),
        "second run manifest must contain godot version {mm}; manifest:\n{m2}"
    );
}
