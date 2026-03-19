use super::*;

#[test]
fn test_unannotated_node_is_fatal() {
    let e = CodegenError::UnannotatedNode {
        description: "missing type on x".to_string(),
        span: Span::dummy(),
    };
    assert!(e.is_fatal());
}

#[test]
fn test_invalid_output_is_fatal() {
    let e = CodegenError::InvalidOutput {
        description: "generated invalid syntax".to_string(),
        span: Span::dummy(),
    };
    assert!(e.is_fatal());
}

#[test]
fn test_unsupported_construct_is_not_fatal() {
    let e = CodegenError::UnsupportedConstruct {
        description: "lambda not yet supported".to_string(),
        span: Span::dummy(),
    };
    assert!(!e.is_fatal());
}

#[test]
fn test_unannotated_node_debug() {
    let e = CodegenError::UnannotatedNode {
        description: "missing".to_string(),
        span: Span::dummy(),
    };
    let s = format!("{e:?}");
    assert!(
        s.contains("UnannotatedNode"),
        "expected 'UnannotatedNode' in debug output:\n{}", s
    );
}

#[test]
fn test_invalid_output_debug() {
    let e = CodegenError::InvalidOutput {
        description: "bad".to_string(),
        span: Span::dummy(),
    };
    let s = format!("{e:?}");
    assert!(
        s.contains("InvalidOutput"),
        "expected 'InvalidOutput' in debug output:\n{}", s
    );
}

#[test]
fn test_unsupported_construct_debug() {
    let e = CodegenError::UnsupportedConstruct {
        description: "lambda".to_string(),
        span: Span::dummy(),
    };
    let s = format!("{e:?}");
    assert!(
        s.contains("UnsupportedConstruct"),
        "expected 'UnsupportedConstruct' in debug output:\n{}", s
    );
}

#[test]
fn test_codegen_error_clone() {
    let e = CodegenError::UnannotatedNode {
        description: "x".to_string(),
        span: Span::dummy(),
    };
    assert_eq!(e.clone(), e);
}

#[test]
fn test_codegen_error_partial_eq_same() {
    let e1 = CodegenError::UnsupportedConstruct {
        description: "lambda".to_string(),
        span: Span::dummy(),
    };
    let e2 = e1.clone();
    assert_eq!(e1, e2);
}

#[test]
fn test_codegen_error_partial_eq_different_variant() {
    let e1 = CodegenError::UnannotatedNode {
        description: "x".to_string(),
        span: Span::dummy(),
    };
    let e2 = CodegenError::UnsupportedConstruct {
        description: "x".to_string(),
        span: Span::dummy(),
    };
    assert_ne!(e1, e2);
}

#[test]
fn test_into_diagnostic_returns_a_diagnostic() {
    let e = CodegenError::UnannotatedNode {
        description: "x".to_string(),
        span: Span::dummy(),
    };
    let _d = e.into_diagnostic(); // must compile and not panic
}

#[test]
fn test_unannotated_node_into_diagnostic_is_error_level() {
    let e = CodegenError::UnannotatedNode {
        description: "x".to_string(),
        span: Span::dummy(),
    };
    let d = e.into_diagnostic();
    assert!(d.is_error());
}

#[test]
fn test_invalid_output_into_diagnostic_is_error_level() {
    let e = CodegenError::InvalidOutput {
        description: "bad syntax".to_string(),
        span: Span::dummy(),
    };
    let d = e.into_diagnostic();
    assert!(d.is_error());
}

#[test]
fn test_unsupported_construct_into_diagnostic_is_not_error_level() {
    let e = CodegenError::UnsupportedConstruct {
        description: "lambda".to_string(),
        span: Span::dummy(),
    };
    let d = e.into_diagnostic();
    // UnsupportedConstruct is non-fatal; its diagnostic should be a warning or note
    assert!(!d.is_error());
}
