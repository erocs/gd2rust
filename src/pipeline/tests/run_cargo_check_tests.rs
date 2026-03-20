use super::*;
use crate::backends::rust_gdext::rust_gdext_pipeline;

// All tests in this file are #[ignore]d — they require a live Rust toolchain
// with gdext dependencies available (cargo check takes ~seconds).

fn make_pipeline_config(output: PathBuf, source: &str) -> (PipelineConfig, PathBuf) {
    let src_file = output.join("test.gd");
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(&src_file, source).unwrap();
    let mut registry_config = RegistryConfig::builtin_only();
    registry_config.source_files = vec![src_file.clone()];
    let emitter_config = EmitterConfig::for_test(output.clone(), "test_cargo");
    let config = PipelineConfig {
        registry_config,
        transpile_files: vec![src_file],
        emitter_config,
    };
    (config, output)
}

#[test]
#[ignore = "requires full Rust toolchain and gdext crate; run manually"]
fn test_simple_node_class_passes_cargo_check() {
    let dir = tempfile::tempdir().unwrap();
    let source = "extends Node\nclass_name SimpleNode\nvar health: int = 100\n";
    let (config, proj_dir) = make_pipeline_config(dir.path().to_path_buf(), source);
    let pipeline = rust_gdext_pipeline();
    let result = pipeline.run(config);
    assert!(result.is_ok(), "pipeline failed: {:?}", result.err());
    // Run cargo check
    let status = std::process::Command::new("cargo")
        .arg("check")
        .current_dir(&proj_dir)
        .status()
        .expect("cargo must be on PATH");
    assert!(status.success(), "cargo check failed for simple node class");
}

#[test]
#[ignore = "requires full Rust toolchain and gdext crate; run manually"]
fn test_class_with_method_passes_cargo_check() {
    let dir = tempfile::tempdir().unwrap();
    let source = "extends Node\nclass_name MyActor\nfunc take_damage(amount: int) -> void:\n    pass\n";
    let (config, proj_dir) = make_pipeline_config(dir.path().to_path_buf(), source);
    let pipeline = rust_gdext_pipeline();
    let result = pipeline.run(config);
    assert!(result.is_ok(), "pipeline failed: {:?}", result.err());
    let status = std::process::Command::new("cargo")
        .arg("check")
        .current_dir(&proj_dir)
        .status()
        .expect("cargo must be on PATH");
    assert!(status.success(), "cargo check failed for class with method");
}

#[test]
#[ignore = "requires full Rust toolchain and gdext crate; run manually"]
fn test_class_with_enum_passes_cargo_check() {
    let dir = tempfile::tempdir().unwrap();
    let source = "extends Node\nclass_name EnumTest\nenum State { IDLE, RUNNING, DEAD }\n";
    let (config, proj_dir) = make_pipeline_config(dir.path().to_path_buf(), source);
    let pipeline = rust_gdext_pipeline();
    let result = pipeline.run(config);
    assert!(result.is_ok(), "pipeline failed: {:?}", result.err());
    let status = std::process::Command::new("cargo")
        .arg("check")
        .current_dir(&proj_dir)
        .status()
        .expect("cargo must be on PATH");
    assert!(status.success(), "cargo check failed for class with enum");
}
