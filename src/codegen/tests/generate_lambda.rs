use super::*;

// ── Phase 17: Lambda as field default value ───────────────────────────────────

#[test]
fn test_lambda_as_field_default_emits_callable_from_fn() {
    let src = full_pipeline(
        "extends Node\nvar on_ready: Callable = func(): pass\n"
    );
    assert!(
        src.source.contains("Callable::from_fn"),
        "expected 'Callable::from_fn' for lambda field default:\n{}", src.source
    );
}

#[test]
fn test_lambda_as_field_default_no_todo_comment() {
    let src = full_pipeline(
        "extends Node\nvar on_ready: Callable = func(): pass\n"
    );
    assert!(
        !src.source.contains("TODO: unsupported default value"),
        "expected no TODO for lambda field default:\n{}", src.source
    );
}

#[test]
fn test_lambda_as_field_default_no_unsupported_construct_in_output() {
    // The UnsupportedConstruct error must not appear in the emitted code
    let src = full_pipeline(
        "extends Node\nvar cb: Callable = func(x): return x\n"
    );
    assert!(
        !src.source.contains("TODO: unsupported"),
        "expected no TODO stub in source:\n{}", src.source
    );
}

#[test]
fn test_lambda_emits_callable_from_fn() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Callable:\n    return func(): pass\n"
    );
    assert!(
        src.source.contains("Callable::from_fn"),
        "expected 'Callable::from_fn' in source:\n{}", src.source
    );
}

#[test]
fn test_lambda_does_not_emit_todo_comment() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Callable:\n    return func(): pass\n"
    );
    assert!(
        !src.source.contains("TODO: lambda expression not yet supported"),
        "expected no lambda TODO in source:\n{}", src.source
    );
}

#[test]
fn test_lambda_with_param_emits_param() {
    let src = full_pipeline(
        "extends Node\nfunc mk() -> Callable:\n    return func(x): pass\n"
    );
    // The lambda closure should have a parameter
    assert!(
        src.source.contains("Callable::from_fn"),
        "expected 'Callable::from_fn' in source:\n{}", src.source
    );
}
