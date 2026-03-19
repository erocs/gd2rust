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
