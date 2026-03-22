use super::*;

// ── await callable.call() codegen ─────────────────────────────────────────────

fn await_callable_src() -> GeneratedSource {
    full_pipeline(
        "extends Node\nvar cb: Callable\nfunc run() -> void:\n    await cb.call()\n"
    )
}

#[test]
fn test_await_callable_call_emits_co_await() {
    let src = await_callable_src();
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' for await callable.call():\n{}", src.source
    );
}

#[test]
fn test_await_callable_call_does_not_emit_todo() {
    let src = await_callable_src();
    assert!(
        !src.source.contains("// TODO: manual await conversion needed"),
        "expected no TODO stub for await callable.call():\n{}", src.source
    );
}

#[test]
fn test_await_callable_call_emits_gdext_coroutines_import() {
    let src = await_callable_src();
    assert!(
        src.source.contains("gdext_coroutines") || src.imports.iter().any(|i| i.contains("gdext_coroutines")),
        "expected gdext_coroutines import for await callable.call():\n{}", src.source
    );
}

#[test]
fn test_await_callable_call_with_args_emits_co_await() {
    let src = full_pipeline(
        "extends Node\nvar cb: Callable\nfunc run(x: int) -> void:\n    await cb.call(x)\n"
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' for await callable.call(x):\n{}", src.source
    );
}
