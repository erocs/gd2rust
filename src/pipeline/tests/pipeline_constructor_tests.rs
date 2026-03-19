use super::*;
use crate::backends::rust_gdext::{RustGdextTypeMap, RustGdextApiMap};

#[test]
fn test_pipeline_new_accepts_trait_objects() {
    let _p = Pipeline::new(
        Box::new(RustGdextTypeMap),
        Box::new(RustGdextApiMap),
    );
}

#[test]
fn test_rust_gdext_pipeline_returns_pipeline() {
    let _p = rust_gdext_pipeline();
}

#[test]
fn test_pipeline_new_and_rust_gdext_pipeline_behave_identically() {
    // Both constructors should produce equivalent pipelines for the rust_gdext backend.
    let dir1 = tempfile::tempdir().unwrap();
    let dir2 = tempfile::tempdir().unwrap();
    let make_config = |dir: &std::path::Path| PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.to_path_buf(), "proj"),
    };

    let p1 = Pipeline::new(
        Box::new(RustGdextTypeMap),
        Box::new(RustGdextApiMap),
    );
    let result1 = p1.run(make_config(dir1.path())).unwrap();
    let result2 = rust_gdext_pipeline().run(make_config(dir2.path())).unwrap();

    // Both should write the same logical set of files
    assert_eq!(
        result1.emit_output.written_files.len(),
        result2.emit_output.written_files.len(),
    );
}
