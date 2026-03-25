use super::*;

#[test]
fn test_class_with_explicit_class_name_emitted_under_that_name() {
    // enemy.gd has `class_name Enemy` → output crate is "enemy"
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(
        dir.path().join("enemy").join("src").join("lib.rs").exists(),
        "enemy crate should be at enemy/src/lib.rs"
    );
}

#[test]
fn test_file_without_class_name_uses_file_stem() {
    // When a GDScript file has no `class_name` declaration, the pipeline must
    // derive the output crate name from the file stem.
    // Per codegen spec: GeneratedSource.class_name = "" when no declaration present;
    // the pipeline (as "the caller") fills it in from the file stem.
    let dir = tempfile::tempdir().unwrap();
    let fixture_dir = tempfile::tempdir().unwrap();
    let fixture_path = fixture_dir.path().join("my_custom.gd");
    std::fs::write(&fixture_path, "extends Node\n").unwrap();

    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![fixture_path.clone()]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    assert!(
        dir.path().join("my_custom").join("src").join("lib.rs").exists(),
        "class name should be derived from file stem 'my_custom' when no class_name declaration"
    );
}

#[test]
fn test_file_without_class_name_uses_pascal_case_struct_name_in_source() {
    // When a GDScript file has no `class_name`, the generated Rust source must use
    // PascalCase(file_stem) as the struct name — not `__GdClass`.
    let dir = tempfile::tempdir().unwrap();
    let fixture_dir = tempfile::tempdir().unwrap();
    let fixture_path = fixture_dir.path().join("coin_pickup.gd");
    std::fs::write(&fixture_path, "extends Node\n").unwrap();

    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![fixture_path.clone()]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    let lib_rs = std::fs::read_to_string(
        dir.path().join("coin_pickup").join("src").join("lib.rs")
    ).expect("lib.rs should exist");
    assert!(
        lib_rs.contains("struct CoinPickup"),
        "struct name should be PascalCase(stem) 'CoinPickup', got:\n{lib_rs}"
    );
    assert!(
        !lib_rs.contains("__GdClass"),
        "__GdClass placeholder must not appear in emitted source:\n{lib_rs}"
    );
}

#[test]
fn test_single_word_file_without_class_name_uses_pascal_case() {
    let dir = tempfile::tempdir().unwrap();
    let fixture_dir = tempfile::tempdir().unwrap();
    let fixture_path = fixture_dir.path().join("bullet.gd");
    std::fs::write(&fixture_path, "extends Node\n").unwrap();

    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![fixture_path.clone()]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
    };
    rust_gdext_pipeline().run(config).unwrap();
    let lib_rs = std::fs::read_to_string(
        dir.path().join("bullet").join("src").join("lib.rs")
    ).expect("lib.rs should exist");
    assert!(
        lib_rs.contains("struct Bullet"),
        "single-word stem 'bullet' → struct 'Bullet':\n{lib_rs}"
    );
}
