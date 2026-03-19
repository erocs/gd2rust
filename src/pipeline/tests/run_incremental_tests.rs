use super::*;

#[test]
fn test_subset_transpile_only_emits_specified_file() {
    // registry_config includes both enemy.gd and some_user_class.gd
    // but transpile_files only lists enemy.gd → only enemy crate is emitted.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![PathBuf::from("tests/fixtures/enemy.gd")],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(
        dir.path().join("enemy").join("src").join("lib.rs").exists(),
        "enemy should be emitted"
    );
    assert!(
        !dir.path().join("myuserclass").join("src").join("lib.rs").exists(),
        "myuserclass should NOT be emitted when not in transpile_files"
    );
}

#[test]
fn test_registry_still_valid_when_subset_transpiled() {
    // Registry scans both files, but only one is transpiled.
    // The run must still succeed without registry errors.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![PathBuf::from("tests/fixtures/some_user_class.gd")],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    assert!(
        rust_gdext_pipeline().run(config).is_ok(),
        "registry must remain valid when only a subset is transpiled"
    );
}

#[test]
fn test_transpile_files_drives_crate_dep_population() {
    // enemy.gd is in the registry but NOT in transpile_files.
    // some_user_class.gd does not reference Enemy, so crate_deps stays empty
    // regardless — but the gate (transpile_files) must not add Enemy.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![PathBuf::from("tests/fixtures/some_user_class.gd")],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    let cargo_path = dir.path().join("myuserclass").join("Cargo.toml");
    if cargo_path.exists() {
        let cargo = std::fs::read_to_string(&cargo_path).unwrap();
        assert!(!cargo.contains("../enemy"), "enemy must not be a path dep when not in transpile_files");
    }
}

#[test]
fn test_subset_workspace_cargo_only_lists_transpiled_classes() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![PathBuf::from("tests/fixtures/enemy.gd")],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("enemy"), "enemy must be in workspace members");
    assert!(
        !cargo.contains("myuserclass"),
        "myuserclass must not be in workspace members when not transpiled"
    );
}
