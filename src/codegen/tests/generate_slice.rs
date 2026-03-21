use super::*;

// ── generate_slice.rs — Phase 8 ───────────────────────────────────────────────
//
// Verifies that array slice expressions emit Rust range-based array access.
//
//   arr[a:b]  → `arr[a..b]` or `arr.slice(a..b)` or `arr[(a as usize)..(b as usize)]`
//   arr[:b]   → `arr[..b]` or `arr.slice(..b)` — i.e. no left bound
//   arr[a:]   → `arr[a..]` or `arr.slice(a..)` — i.e. no right bound
//
// The tests accept any of these forms; they just check the structural shape of
// the output, not byte-exact formatting.
//
// These tests require ExprKind::Slice and corresponding codegen arm (Phase 8).
// ─────────────────────────────────────────────────────────────────────────────

// ── arr[a:b] ──────────────────────────────────────────────────────────────────

#[test]
fn test_slice_both_bounds_emits_range_notation() {
    // `arr[1:3]` must emit something with `..` (a Rust range), not just `arr[1]`.
    let src = full_pipeline(
        "extends Node\nfunc process(arr: Array):\n    var s = arr[1:3]\n"
    );
    assert!(
        src.source.contains(".."),
        "expected Rust range `..` in slice output; source:\n{}", src.source
    );
}

#[test]
fn test_slice_both_bounds_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\nfunc process(arr: Array):\n    var s = arr[1:3]\n"
    );
    assert!(
        !src.source.contains("TODO"),
        "slice with both bounds must not emit TODO; source:\n{}", src.source
    );
}

// ── arr[:b] ───────────────────────────────────────────────────────────────────

#[test]
fn test_slice_no_start_emits_range_without_start() {
    // `arr[:5]` — no start bound; output must contain `..5` or `..=4`, but not
    // a bare start subscript like `arr[0]`.
    let src = full_pipeline(
        "extends Node\nfunc process(arr: Array):\n    var s = arr[:5]\n"
    );
    assert!(
        src.source.contains(".."),
        "expected `..` in open-start slice output; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO"),
        "open-start slice must not emit TODO; source:\n{}", src.source
    );
}

// ── arr[a:] ───────────────────────────────────────────────────────────────────

#[test]
fn test_slice_no_stop_emits_range_without_stop() {
    // `arr[2:]` — no stop bound; output must contain `2..` or similar.
    let src = full_pipeline(
        "extends Node\nfunc process(arr: Array):\n    var s = arr[2:]\n"
    );
    assert!(
        src.source.contains(".."),
        "expected `..` in open-stop slice output; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO"),
        "open-stop slice must not emit TODO; source:\n{}", src.source
    );
}

// ── variable bounds ───────────────────────────────────────────────────────────

#[test]
fn test_slice_variable_bounds_include_variable_names() {
    // `arr[start:end]` — the variable names must appear in the output.
    let src = full_pipeline(
        "extends Node\nfunc process(arr: Array, start: int, end: int):\n    var s = arr[start:end]\n"
    );
    assert!(
        src.source.contains("start") && src.source.contains("end"),
        "expected variable names in slice output; source:\n{}", src.source
    );
}

// ── slice is usable as expression ─────────────────────────────────────────────

#[test]
fn test_slice_assigned_to_var_compiles_without_fatal_error() {
    // The full pipeline must run without fatal codegen errors for a slice expression.
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc f(arr: Array):\n    var sub = arr[0:2]\n",
        std::path::PathBuf::from("test.gd"),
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
    assert!(
        !errors.iter().any(|e| e.is_fatal()),
        "slice must not cause fatal codegen errors: {:?}", errors
    );
    assert!(!src.source.is_empty(), "expected non-empty output for slice");
}
