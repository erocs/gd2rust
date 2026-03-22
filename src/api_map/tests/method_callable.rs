use super::*;

fn callable() -> InferredType { InferredType::Callable }

// ── is_valid ─────────────────────────────────────────────────────────────────

#[test]
fn test_callable_is_valid_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&callable(), "is_valid", &[]).is_some());
}

#[test]
fn test_callable_is_valid_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&callable(), "is_valid", &[]).unwrap();
    assert!(
        r.expression.contains("is_valid"),
        "expected 'is_valid' in: {:?}", r.expression
    );
}

#[test]
fn test_callable_is_valid_uses_self_substitution() {
    let r = RustGdextApiMap.map_method_call(&callable(), "is_valid", &[]).unwrap();
    // The receiver placeholder must be present so it substitutes correctly at call site.
    assert!(
        r.expression.contains("{self}"),
        "expected '{{self}}' substitution placeholder in: {:?}", r.expression
    );
}

// ── call (no args) ───────────────────────────────────────────────────────────

#[test]
fn test_callable_call_no_args_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&callable(), "call", &[]).is_some());
}

#[test]
fn test_callable_call_no_args_expression_contains_call() {
    let r = RustGdextApiMap.map_method_call(&callable(), "call", &[]).unwrap();
    assert!(
        r.expression.contains("call"),
        "expected 'call' in: {:?}", r.expression
    );
}

// ── call (with arg) ──────────────────────────────────────────────────────────

#[test]
fn test_callable_call_with_arg_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&callable(), "call", &[InferredType::Variant]).is_some()
    );
}

// ── call_deferred ────────────────────────────────────────────────────────────

#[test]
fn test_callable_call_deferred_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&callable(), "call_deferred", &[]).is_some());
}

#[test]
fn test_callable_call_deferred_expression_contains_deferred() {
    let r = RustGdextApiMap.map_method_call(&callable(), "call_deferred", &[]).unwrap();
    assert!(
        r.expression.contains("deferred") || r.expression.contains("call_deferred"),
        "expected deferred variant in: {:?}", r.expression
    );
}

// ── bind ─────────────────────────────────────────────────────────────────────

#[test]
fn test_callable_bind_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&callable(), "bind", &[InferredType::Int]).is_some()
    );
}

#[test]
fn test_callable_bind_expression_contains_bind() {
    let r = RustGdextApiMap.map_method_call(&callable(), "bind", &[InferredType::Int]).unwrap();
    assert!(
        r.expression.contains("bind"),
        "expected 'bind' in: {:?}", r.expression
    );
}

#[test]
fn test_callable_bind_converts_arg_to_variant() {
    let r = RustGdextApiMap.map_method_call(&callable(), "bind", &[InferredType::Int]).unwrap();
    assert!(
        r.expression.contains("to_variant") || r.expression.contains("Variant"),
        "bind must convert argument to Variant in: {:?}", r.expression
    );
}

// ── unbind ───────────────────────────────────────────────────────────────────

#[test]
fn test_callable_unbind_returns_some() {
    assert!(
        RustGdextApiMap.map_method_call(&callable(), "unbind", &[InferredType::Int]).is_some()
    );
}

#[test]
fn test_callable_unbind_expression_contains_unbind() {
    let r = RustGdextApiMap.map_method_call(&callable(), "unbind", &[InferredType::Int]).unwrap();
    assert!(
        r.expression.contains("unbind"),
        "expected 'unbind' in: {:?}", r.expression
    );
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_callable_unknown_method_returns_none() {
    assert!(
        RustGdextApiMap.map_method_call(&callable(), "nonexistent_method", &[]).is_none(),
        "unknown Callable method must return None"
    );
}

// ── no spurious imports ──────────────────────────────────────────────────────

#[test]
fn test_callable_is_valid_has_no_required_imports() {
    let r = RustGdextApiMap.map_method_call(&callable(), "is_valid", &[]).unwrap();
    assert!(
        r.required_imports.is_empty(),
        "is_valid should have no imports, got: {:?}", r.required_imports
    );
}
