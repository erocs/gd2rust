use super::*;

// ── generate_assert.rs — Phase 6 ─────────────────────────────────────────────
//
// Verifies that:
//   assert(cond)        → `assert!(cond);`
//   assert(cond, "msg") → `assert!(cond, "msg");`
//   breakpoint          → emits a `// breakpoint` comment (non-fatal)
//
// These tests require StmtKind::Assert and StmtKind::Breakpoint to exist in
// the AST (Phase 6 additions), and corresponding codegen arms.
// ─────────────────────────────────────────────────────────────────────────────

// ── assert(cond) ─────────────────────────────────────────────────────────────

#[test]
fn test_assert_no_message_emits_assert_macro() {
    let src = full_pipeline(
        "extends Node\nfunc validate(x: int):\n    assert(x > 0)\n"
    );
    assert!(
        src.source.contains("assert!("),
        "expected assert!( in source:\n{}", src.source
    );
}

#[test]
fn test_assert_no_message_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc validate(x: int):\n    assert(x > 0)\n"
    );
    assert!(
        !src.source.contains("TODO"),
        "assert without message must not emit TODO; source:\n{}", src.source
    );
}

#[test]
fn test_assert_with_condition_expression_emitted() {
    // The condition expression must appear inside the assert!()
    let src = full_pipeline(
        "extends Node\nfunc check(hp: int):\n    assert(hp >= 0)\n"
    );
    assert!(
        src.source.contains("hp >= 0") || src.source.contains("hp > -1"),
        "expected condition in assert!(...); source:\n{}", src.source
    );
}

// ── assert(cond, msg) ────────────────────────────────────────────────────────

#[test]
fn test_assert_with_message_emits_assert_macro_with_message() {
    let src = full_pipeline(
        "extends Node\nfunc verify(ok: bool):\n    assert(ok, \"must be true\")\n"
    );
    assert!(
        src.source.contains("assert!("),
        "expected assert!( in source:\n{}", src.source
    );
    assert!(
        src.source.contains("must be true"),
        "expected message text in source:\n{}", src.source
    );
}

#[test]
fn test_assert_with_message_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc verify(ok: bool):\n    assert(ok, \"invariant violated\")\n"
    );
    assert!(
        !src.source.contains("TODO"),
        "assert with message must not emit TODO; source:\n{}", src.source
    );
}

// ── breakpoint ───────────────────────────────────────────────────────────────

#[test]
fn test_breakpoint_emits_comment() {
    // `breakpoint` is not supported in Rust; must emit a `// breakpoint` comment.
    let src = full_pipeline(
        "extends Node\nfunc debug_hook():\n    breakpoint\n"
    );
    assert!(
        src.source.contains("// breakpoint") || src.source.contains("//breakpoint"),
        "expected breakpoint comment in source:\n{}", src.source
    );
}

#[test]
fn test_breakpoint_is_non_fatal_errors_only() {
    // breakpoint emits UnsupportedConstruct (non-fatal) — the overall
    // generation must still succeed and produce source.
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc debug_hook():\n    breakpoint\n",
        std::path::PathBuf::from("test.gd")
    );
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &std::collections::HashSet::new(),
    );
    // Must have no fatal errors
    assert!(
        !errors.iter().any(|e| e.is_fatal()),
        "breakpoint must not cause fatal codegen errors: {:?}", errors
    );
    // Source must still be non-empty
    assert!(
        !src.source.is_empty(),
        "expected non-empty source when breakpoint present"
    );
    // There must be at least one non-fatal error mentioning breakpoint
    assert!(
        !errors.is_empty(),
        "expected at least one UnsupportedConstruct error for breakpoint"
    );
}
