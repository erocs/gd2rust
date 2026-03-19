use super::*;

#[test]
fn test_clean_code_no_diagnostics() {
    let result = infer_str("var x: int = 42\nfunc foo() -> int:\n    return x\n");
    assert!(result.diagnostics.is_empty());
}

#[test]
fn test_unknown_name_in_function_emits_error() {
    let result = infer_str("func foo():\n    var x = truly_undefined_xyz\n");
    assert!(has_error(&result));
}

#[test]
fn test_arity_mismatch_too_few_args_emits_error() {
    let result = infer_str(
        "func add(a: int, b: int) -> int:\n    return a + b\n\nfunc test():\n    add(1)\n",
    );
    assert!(has_error(&result));
}

#[test]
fn test_arity_mismatch_too_many_args_emits_error() {
    let result = infer_str(
        "func add(a: int) -> int:\n    return a\n\nfunc test():\n    add(1, 2, 3)\n",
    );
    assert!(has_error(&result));
}

#[test]
fn test_diagnostic_has_span_field() {
    let result = infer_str("var x: MissingType\n");
    for d in &result.diagnostics {
        let _ = &d.span;
    }
}

#[test]
fn test_diagnostic_has_message_field() {
    let result = infer_str("var x: MissingType\n");
    for d in &result.diagnostics {
        assert!(!d.message.is_empty(), "diagnostic message was empty");
    }
}

#[test]
fn test_unknown_type_warning_not_error() {
    let result = infer_str("var x: SomeUnknownClass\n");
    assert!(!result.diagnostics.iter().any(|d| d.is_error()));
    assert!(result.diagnostics.iter().any(|d| d.is_warning()));
}

#[test]
fn test_infer_returns_file_even_with_errors() {
    // Contract: file is always returned even when diagnostics has errors
    let result = infer_str("extends TotallyMissingBase\nvar x: int\n");
    assert!(has_error(&result));
    assert!(!result.file.items.is_empty());
}
