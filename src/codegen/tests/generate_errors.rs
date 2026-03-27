use super::*;

#[test]
fn test_unannotated_node_produces_fatal_error() {
    // Build AST without running infer() — all inferred_type slots are None
    let file = parse_only("extends Node\nvar x: int\n");
    let type_env = TypeEnvBuilder::new().build();
    let (_, errors) = generate(
        &file,
        &type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
        &std::collections::HashMap::new(),
    );
    assert!(errors.iter().any(|e| e.is_fatal()));
    assert!(matches!(errors[0], CodegenError::UnannotatedNode { .. }));
}

#[test]
fn test_generate_always_returns_generated_source_even_with_fatal_errors() {
    // generate() must always return a GeneratedSource; errors are in the Vec
    let file = parse_only("extends Node\nvar x: int\n");
    let type_env = TypeEnvBuilder::new().build();
    let (src, errors) = generate(
        &file,
        &type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
        &std::collections::HashMap::new(),
    );
    assert!(errors.iter().any(|e| e.is_fatal()));
    // src must still be returned (struct is always present, even if unusable)
    let _ = src;
}

#[test]
fn test_unsupported_construct_error_is_not_fatal() {
    // Direct construction — does not require a specific AST trigger
    let e = CodegenError::UnsupportedConstruct {
        description: "match expression not yet supported".to_string(),
        span: Span::dummy(),
    };
    assert!(!e.is_fatal());
}

#[test]
fn test_unsupported_construct_into_diagnostic_message_contains_description() {
    let e = CodegenError::UnsupportedConstruct {
        description: "lambda not yet supported".to_string(),
        span: Span::dummy(),
    };
    let d = e.into_diagnostic();
    assert!(d.message.contains("lambda") || d.message.contains("not yet supported"));
}

#[test]
fn test_unannotated_node_into_diagnostic_message_contains_description() {
    let e = CodegenError::UnannotatedNode {
        description: "missing type on var x".to_string(),
        span: Span::dummy(),
    };
    let d = e.into_diagnostic();
    assert!(d.message.contains("missing") || d.message.contains("var x"));
}
