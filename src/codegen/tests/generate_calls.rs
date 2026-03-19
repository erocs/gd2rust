use super::*;

#[test]
fn test_print_maps_to_godot_print_macro() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print(\"hello\")\n"
    );
    assert!(
        src.source.contains("godot_print!"),
        "expected 'godot_print!' in source:\n{}", src.source
    );
}

#[test]
fn test_print_raw_call_not_in_output() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    print(\"hello\")\n"
    );
    // The GDScript `print("hello")` call must be replaced, not emitted verbatim
    assert!(
        !src.source.contains("print(\"hello\")"),
        "expected 'print(\"hello\")' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_get_node_call_mapped_via_method_map() {
    // get_node() is a node self-method; api_map.map_method_call() handles it
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var n = get_node(NodePath(\"Label\"))\n"
    );
    // Should not be emitted as a bare GDScript call
    assert!(
        !src.source.contains("get_node(NodePath("),
        "expected 'get_node(NodePath(' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_unmapped_free_call_emitted_verbatim() {
    // A free call not in the ApiMap must be emitted unchanged (fallthrough contract).
    // `my_custom_func` is not a GDScript built-in and will not be in RustGdextApiMap.
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    my_custom_func()\n"
    );
    assert!(
        src.source.contains("my_custom_func"),
        "unmapped free call must appear in output verbatim"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Phase 2 built-in calls — end-to-end codegen coverage
// These verify that each built-in is routed through RustGdextApiMap (not emitted
// verbatim as the raw GDScript call) across the full lex→parse→infer→generate
// pipeline. The api_map unit tests cover the exact mapped form; these cover that
// the full pipeline wires the mapping correctly.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_push_error_call_mapped_not_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc report():\n    push_error(\"something failed\")\n"
    );
    assert!(
        !src.source.contains("push_error("),
        "push_error() should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_abs_call_mapped_not_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc use_abs(x: int):\n    var result = abs(x)\n"
    );
    assert!(
        !src.source.contains("abs(x)"),
        "abs(x) should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_min_call_mapped_not_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc use_min(a: int, b: int):\n    var result = min(a, b)\n"
    );
    assert!(
        !src.source.contains("min(a, b)"),
        "min(a, b) should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_max_call_mapped_not_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc use_max(a: int, b: int):\n    var result = max(a, b)\n"
    );
    assert!(
        !src.source.contains("max(a, b)"),
        "max(a, b) should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_clamp_call_mapped_not_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc use_clamp(x: int, lo: int, hi: int):\n    var result = clamp(x, lo, hi)\n"
    );
    assert!(
        !src.source.contains("clamp(x, lo, hi)"),
        "clamp() should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_len_call_mapped_not_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc get_size(items: Array):\n    var n = len(items)\n"
    );
    assert!(
        !src.source.contains("len(items)"),
        "len() should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_unsupported_construct_emits_todo_comment() {
    // Lambda / anonymous function expressions (`func(): ...`) are not supported
    // in phase 1 — codegen must emit a `// TODO: <description>` comment at the
    // relevant site and continue without a fatal error.
    let (src, errors) = {
        let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let (tokens, _) = lex(
            "extends Node\nvar f = func(): pass\n",
            PathBuf::from("test.gd"),
        );
        let (file, _) = parse(&tokens);
        let infer_result = infer(file, &registry);
        generate(
            &infer_result.file,
            &infer_result.type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &HashSet::new(),
        )
    };
    // Must be non-fatal — file generation continues
    assert!(
        !errors.iter().any(|e| e.is_fatal()),
        "lambda expression must produce a non-fatal UnsupportedConstruct, not a fatal error"
    );
    assert!(
        errors.iter().any(|e| matches!(e, CodegenError::UnsupportedConstruct { .. })),
        "expected UnsupportedConstruct error for lambda expression"
    );
    // The emitted source must contain a TODO comment in place of the unsupported construct
    assert!(
        src.source.contains("// TODO"),
        "unsupported construct must emit a // TODO comment; source:\n{}", src.source
    );
}
