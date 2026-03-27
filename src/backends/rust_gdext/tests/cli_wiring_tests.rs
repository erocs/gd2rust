use super::*;

// ── CLI wiring / pipeline smoke tests ─────────────────────────────────────────

#[test]
fn test_rust_gdext_pipeline_processes_simple_class() {
    use std::path::PathBuf;
    use crate::lexer::lex;
    use crate::parser::parse;
    use crate::type_inferrer::infer;
    use crate::class_registry::{ClassRegistry, RegistryConfig};
    use crate::codegen::generate;
    use std::collections::HashSet;

    let source = "extends Node\nclass_name MyClass\n";
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    let (gen, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
        &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()), "fatal errors: {:?}", errors);
    assert!(gen.source.contains("MyClass"), "expected 'MyClass' in output");
}

#[test]
fn test_rust_gdext_pipeline_fn_returns_pipeline() {
    let p = rust_gdext_pipeline();
    // Pipeline is created without panicking
    let _ = p;
}

#[test]
fn test_pipeline_config_can_be_built() {
    let _cfg = PipelineConfig {
        registry_config: crate::class_registry::RegistryConfig::builtin_only(),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(
            std::path::PathBuf::from("output"), "test_game"
        ),
    };
}
