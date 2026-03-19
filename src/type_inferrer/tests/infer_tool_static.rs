use super::*;

#[test]
fn test_infer_preserves_file_is_tool() {
    // The inferrer must not strip or override the parser-set is_tool flag.
    // Fails to compile until `pub is_tool: bool` is added to `ast::File`.
    let result = infer_str("@tool\nextends Node\n");
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    assert!(
        result.file.is_tool,
        "expected file.is_tool to be preserved through type inference"
    );
}

#[test]
fn test_no_tool_annotation_file_is_tool_false_after_infer() {
    let result = infer_str("extends Node\n");
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    assert!(
        !result.file.is_tool,
        "expected file.is_tool to remain false when @tool is absent"
    );
}

#[test]
fn test_infer_preserves_classvar_is_static() {
    // The inferrer must not strip or override the parser-set is_static flag.
    // Fails to compile until `pub is_static: bool` is added to `ast::ClassVar`.
    let result = infer_str("extends Node\nstatic var count: int\n");
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let cv = result.file.items.iter()
        .find_map(|i| i.as_class_var())
        .expect("expected a ClassVar");
    assert!(
        cv.is_static,
        "expected ClassVar.is_static to be preserved through type inference"
    );
}

#[test]
fn test_infer_static_var_type_int() {
    let result = infer_str("extends Node\nstatic var count: int\n");
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let cv = result.file.items.iter()
        .find_map(|i| i.as_class_var())
        .expect("expected a ClassVar");
    assert_eq!(
        cv.inferred_type,
        Some(InferredType::Int),
        "expected static var 'count: int' to be inferred as Int"
    );
}
