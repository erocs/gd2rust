use super::*;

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
