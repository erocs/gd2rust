//! Exhaustive unit tests for the `codegen` module.
//!
//! Tests are written against the specification in `docs/api/codegen.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use std::collections::HashSet;
use std::path::PathBuf;
use super::{generate, CodegenError, GeneratedSource};
use crate::lexer::lex;
use crate::parser::parse;
use crate::type_inferrer::infer;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::shared::{Span, TypeEnvBuilder};
use crate::backends::rust_gdext::{RustGdextTypeMap, RustGdextApiMap};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Run the full pipeline (lex → parse → infer → generate) and return GeneratedSource.
/// Panics if there are inference errors or fatal codegen errors.
fn full_pipeline(source: &str) -> GeneratedSource {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    assert!(
        !infer_result.diagnostics.iter().any(|d| d.is_error()),
        "infer errors: {:?}", infer_result.diagnostics
    );
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()), "fatal codegen errors: {:?}", errors);
    src
}

/// Parse without running the type inferrer — all inferred_type slots remain None.
/// Used to construct unannotated ASTs that trigger UnannotatedNode errors.
fn parse_only(source: &str) -> crate::ast::File {
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    file
}

// ─────────────────────────────────────────────────────────────────────────────
// GeneratedSource — struct fields and into_full_source()
// ─────────────────────────────────────────────────────────────────────────────

mod generated_source {
    use super::*;

    #[test]
    fn test_generated_source_fields_accessible() {
        let gs = GeneratedSource {
            class_name: "Player".to_string(),
            source: "pub struct Player {}".to_string(),
            imports: vec!["use godot::prelude::*;".to_string()],
            crate_deps: vec!["Enemy".to_string()],
        };
        assert_eq!(gs.class_name, "Player");
        assert_eq!(gs.source, "pub struct Player {}");
        assert_eq!(gs.imports, vec!["use godot::prelude::*;"]);
        assert_eq!(gs.crate_deps, vec!["Enemy"]);
    }

    #[test]
    fn test_generated_source_debug_is_non_empty() {
        let gs = GeneratedSource {
            class_name: "Player".to_string(),
            source: "".to_string(),
            imports: vec![],
            crate_deps: vec![],
        };
        assert!(!format!("{gs:?}").is_empty());
    }

    #[test]
    fn test_generated_source_clone() {
        let gs = GeneratedSource {
            class_name: "Player".to_string(),
            source: "src".to_string(),
            imports: vec!["use foo;".to_string()],
            crate_deps: vec![],
        };
        assert_eq!(gs.clone(), gs);
    }

    #[test]
    fn test_generated_source_partial_eq_same() {
        let a = GeneratedSource {
            class_name: "X".to_string(),
            source: "s".to_string(),
            imports: vec![],
            crate_deps: vec![],
        };
        let b = a.clone();
        assert_eq!(a, b);
    }

    #[test]
    fn test_generated_source_partial_eq_different_class_name() {
        let a = GeneratedSource {
            class_name: "A".to_string(),
            source: "s".to_string(),
            imports: vec![],
            crate_deps: vec![],
        };
        let b = GeneratedSource {
            class_name: "B".to_string(),
            source: "s".to_string(),
            imports: vec![],
            crate_deps: vec![],
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_into_full_source_no_imports_returns_source() {
        let gs = GeneratedSource {
            class_name: "Player".to_string(),
            source: "pub struct Player {}".to_string(),
            imports: vec![],
            crate_deps: vec![],
        };
        let full = gs.into_full_source();
        assert!(full.contains("pub struct Player {}"));
    }

    #[test]
    fn test_into_full_source_prepends_imports_before_source() {
        let gs = GeneratedSource {
            class_name: "Player".to_string(),
            source: "pub struct Player {}".to_string(),
            imports: vec!["use godot::prelude::*;".to_string()],
            crate_deps: vec![],
        };
        let full = gs.into_full_source();
        let import_pos = full.find("use godot::prelude::*;").unwrap();
        let source_pos = full.find("pub struct Player {}").unwrap();
        assert!(import_pos < source_pos, "imports must appear before source body");
    }

    #[test]
    fn test_into_full_source_multiple_imports_all_present() {
        let gs = GeneratedSource {
            class_name: "Player".to_string(),
            source: "fn foo() {}".to_string(),
            imports: vec![
                "use godot::prelude::*;".to_string(),
                "use rand;".to_string(),
            ],
            crate_deps: vec![],
        };
        let full = gs.into_full_source();
        assert!(full.contains("use godot::prelude::*;"));
        assert!(full.contains("use rand;"));
        assert!(full.contains("fn foo() {}"));
    }

    #[test]
    fn test_crate_deps_empty_by_default_when_no_user_refs() {
        let gs = full_pipeline("extends Node\nvar speed: float\n");
        assert!(gs.crate_deps.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// CodegenError — variants, is_fatal(), into_diagnostic()
// ─────────────────────────────────────────────────────────────────────────────

mod codegen_error {
    use super::*;

    #[test]
    fn test_unannotated_node_is_fatal() {
        let e = CodegenError::UnannotatedNode {
            description: "missing type on x".to_string(),
            span: Span::dummy(),
        };
        assert!(e.is_fatal());
    }

    #[test]
    fn test_invalid_output_is_fatal() {
        let e = CodegenError::InvalidOutput {
            description: "generated invalid syntax".to_string(),
            span: Span::dummy(),
        };
        assert!(e.is_fatal());
    }

    #[test]
    fn test_unsupported_construct_is_not_fatal() {
        let e = CodegenError::UnsupportedConstruct {
            description: "lambda not yet supported".to_string(),
            span: Span::dummy(),
        };
        assert!(!e.is_fatal());
    }

    #[test]
    fn test_unannotated_node_debug() {
        let e = CodegenError::UnannotatedNode {
            description: "missing".to_string(),
            span: Span::dummy(),
        };
        let s = format!("{e:?}");
        assert!(s.contains("UnannotatedNode"));
    }

    #[test]
    fn test_invalid_output_debug() {
        let e = CodegenError::InvalidOutput {
            description: "bad".to_string(),
            span: Span::dummy(),
        };
        let s = format!("{e:?}");
        assert!(s.contains("InvalidOutput"));
    }

    #[test]
    fn test_unsupported_construct_debug() {
        let e = CodegenError::UnsupportedConstruct {
            description: "lambda".to_string(),
            span: Span::dummy(),
        };
        let s = format!("{e:?}");
        assert!(s.contains("UnsupportedConstruct"));
    }

    #[test]
    fn test_codegen_error_clone() {
        let e = CodegenError::UnannotatedNode {
            description: "x".to_string(),
            span: Span::dummy(),
        };
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_codegen_error_partial_eq_same() {
        let e1 = CodegenError::UnsupportedConstruct {
            description: "lambda".to_string(),
            span: Span::dummy(),
        };
        let e2 = e1.clone();
        assert_eq!(e1, e2);
    }

    #[test]
    fn test_codegen_error_partial_eq_different_variant() {
        let e1 = CodegenError::UnannotatedNode {
            description: "x".to_string(),
            span: Span::dummy(),
        };
        let e2 = CodegenError::UnsupportedConstruct {
            description: "x".to_string(),
            span: Span::dummy(),
        };
        assert_ne!(e1, e2);
    }

    #[test]
    fn test_into_diagnostic_returns_a_diagnostic() {
        let e = CodegenError::UnannotatedNode {
            description: "x".to_string(),
            span: Span::dummy(),
        };
        let _d = e.into_diagnostic(); // must compile and not panic
    }

    #[test]
    fn test_unannotated_node_into_diagnostic_is_error_level() {
        let e = CodegenError::UnannotatedNode {
            description: "x".to_string(),
            span: Span::dummy(),
        };
        let d = e.into_diagnostic();
        assert!(d.is_error());
    }

    #[test]
    fn test_invalid_output_into_diagnostic_is_error_level() {
        let e = CodegenError::InvalidOutput {
            description: "bad syntax".to_string(),
            span: Span::dummy(),
        };
        let d = e.into_diagnostic();
        assert!(d.is_error());
    }

    #[test]
    fn test_unsupported_construct_into_diagnostic_is_not_error_level() {
        let e = CodegenError::UnsupportedConstruct {
            description: "lambda".to_string(),
            span: Span::dummy(),
        };
        let d = e.into_diagnostic();
        // UnsupportedConstruct is non-fatal; its diagnostic should be a warning or note
        assert!(!d.is_error());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — struct output
// ─────────────────────────────────────────────────────────────────────────────

mod generate_struct {
    use super::*;

    #[test]
    fn test_struct_emitted_with_pub_keyword() {
        let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
        assert!(src.source.contains("pub struct Player"));
    }

    #[test]
    fn test_struct_has_base_field_from_extends() {
        let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
        assert!(src.source.contains("Base<CharacterBody2D>"));
    }

    #[test]
    fn test_class_name_set_in_generated_source() {
        let src = full_pipeline("class_name Player\nextends CharacterBody2D\n");
        assert_eq!(src.class_name, "Player");
    }

    #[test]
    fn test_extends_node_produces_base_node() {
        let src = full_pipeline("class_name Enemy\nextends Node\n");
        assert!(src.source.contains("Base<Node>"));
    }

    #[test]
    fn test_extends_node2d_produces_base_node2d() {
        let src = full_pipeline("extends Node2D\n");
        assert!(src.source.contains("Base<Node2D>"));
    }

    #[test]
    fn test_class_name_empty_when_no_class_name_declaration() {
        // When no `class_name` statement is present, GeneratedSource.class_name must be ""
        // (the caller derives a name from the file stem before writing to disk).
        let src = full_pipeline("extends Node2D\n");
        assert_eq!(
            src.class_name, "",
            "class_name should be empty string when no class_name declaration is present"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — field declarations
// ─────────────────────────────────────────────────────────────────────────────

mod generate_fields {
    use super::*;

    #[test]
    fn test_export_field_gets_export_attribute() {
        let src = full_pipeline("extends Node\n@export var speed: float = 200.0\n");
        assert!(src.source.contains("#[export]"));
    }

    #[test]
    fn test_export_float_field_maps_to_f64() {
        let src = full_pipeline("extends Node\n@export var speed: float = 200.0\n");
        assert!(src.source.contains("speed: f64"));
    }

    #[test]
    fn test_export_int_field_maps_to_i64() {
        let src = full_pipeline("extends Node\n@export var health: int = 100\n");
        assert!(src.source.contains("health: i64"));
    }

    #[test]
    fn test_export_bool_field_maps_to_bool() {
        let src = full_pipeline("extends Node\n@export var active: bool = true\n");
        assert!(src.source.contains("active: bool"));
    }

    #[test]
    fn test_onready_field_gets_onready_attribute() {
        let src = full_pipeline("extends Node\n@onready var label: Node = null\n");
        assert!(src.source.contains("#[init(node =") || src.source.contains("#[onready]"));
    }

    #[test]
    fn test_non_annotated_field_present_without_export() {
        let src = full_pipeline("extends Node\nvar speed: float\n");
        assert!(src.source.contains("speed: f64"));
        assert!(!src.source.contains("#[export]"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — method declarations
// ─────────────────────────────────────────────────────────────────────────────

mod generate_methods {
    use super::*;

    #[test]
    fn test_virtual_method_emitted_in_trait_impl_block() {
        let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
        assert!(src.source.contains("impl INode2D for"));
    }

    #[test]
    fn test_virtual_ready_has_fn_ready_not_fn_underscore_ready() {
        // In gdext, _ready() maps to fn ready() in the virtual trait impl
        let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
        assert!(src.source.contains("fn ready("));
    }

    #[test]
    fn test_virtual_method_not_in_godot_api_impl_block() {
        let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
        // virtual methods must NOT appear under #[func] in the godot_api impl
        assert!(!src.source.contains("#[func]\n    pub fn ready"));
        assert!(!src.source.contains("#[func]\npub fn ready"));
    }

    #[test]
    fn test_public_method_in_api_impl_with_func_attribute() {
        let src = full_pipeline(
            "extends Node\nfunc take_damage(amount: int) -> void:\n    pass\n"
        );
        assert!(src.source.contains("#[func]"));
        assert!(src.source.contains("pub fn take_damage"));
    }

    #[test]
    fn test_public_method_param_typed_correctly() {
        let src = full_pipeline(
            "extends Node\nfunc take_damage(amount: int) -> void:\n    pass\n"
        );
        assert!(src.source.contains("amount: i64"));
    }

    #[test]
    fn test_private_non_virtual_method_in_plain_impl() {
        // _my_helper does not match any virtual method in Node — should be a plain impl fn
        let src = full_pipeline("extends Node\nfunc _my_helper():\n    pass\n");
        // plain impl method: no #[func], no virtual trait impl
        assert!(!src.source.contains("#[func]"));
        assert!(!src.source.contains("impl INode for"));
    }

    #[test]
    fn test_void_return_omits_arrow() {
        let src = full_pipeline(
            "extends Node\nfunc do_thing() -> void:\n    pass\n"
        );
        assert!(!src.source.contains("->"));
    }

    #[test]
    fn test_non_void_return_has_arrow_and_type() {
        let src = full_pipeline(
            "extends Node\nfunc get_health() -> int:\n    return 100\n"
        );
        assert!(src.source.contains("->"));
        assert!(src.source.contains("i64"));
    }

    #[test]
    fn test_coroutine_function_gets_coroutine_attribute() {
        let src = full_pipeline(
            "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n"
        );
        assert!(src.source.contains("#[coroutine]"));
    }

    #[test]
    fn test_non_coroutine_function_has_no_coroutine_attribute() {
        let src = full_pipeline(
            "extends Node\nfunc regular():\n    pass\n"
        );
        assert!(!src.source.contains("#[coroutine]"));
    }

    #[test]
    fn test_multiple_methods_all_emitted() {
        let src = full_pipeline(
            "extends Node\nfunc foo():\n    pass\nfunc bar():\n    pass\n"
        );
        assert!(src.source.contains("fn foo("));
        assert!(src.source.contains("fn bar("));
    }

    #[test]
    fn test_static_method_emitted() {
        let src = full_pipeline(
            "extends Node\nstatic func create() -> Node:\n    return Node.new()\n"
        );
        assert!(src.source.contains("fn create("));
    }

    #[test]
    fn test_static_method_has_no_self_param() {
        // static func maps to an associated function — no &self or &mut self
        let src = full_pipeline(
            "extends Node\nstatic func create() -> Node:\n    return Node.new()\n"
        );
        // The signature must not contain self as a parameter
        // Find the fn create( ... ) signature and verify no self before closing )
        let fn_pos = src.source.find("fn create(").expect("fn create not found");
        let paren_end = src.source[fn_pos..].find(')').expect("closing ) not found");
        let params = &src.source[fn_pos..fn_pos + paren_end];
        assert!(!params.contains("self"), "static func must not have self param; got: {params}");
    }

    #[test]
    fn test_combined_virtual_public_private_methods() {
        // All three routing types in one class — verifies ordering / impl-block correctness
        let src = full_pipeline(
            "extends Node2D\n\
             func _ready():\n    pass\n\
             func take_damage(amount: int) -> void:\n    pass\n\
             func _my_helper():\n    pass\n"
        );
        // Virtual _ready → impl INode2D for
        assert!(src.source.contains("impl INode2D for"), "virtual impl block missing");
        assert!(src.source.contains("fn ready("), "fn ready missing");
        // Public take_damage → #[func] pub fn
        assert!(src.source.contains("#[func]"), "#[func] missing");
        assert!(src.source.contains("pub fn take_damage"), "take_damage missing");
        // Private helper → plain fn, no #[func], no virtual trait
        assert!(src.source.contains("fn _my_helper(") || src.source.contains("fn my_helper("),
            "private helper fn missing");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — signal declarations
// ─────────────────────────────────────────────────────────────────────────────

mod generate_signals {
    use super::*;

    #[test]
    fn test_signal_declaration_has_signal_attribute() {
        let src = full_pipeline(
            "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
        );
        assert!(src.source.contains("#[signal]"));
    }

    #[test]
    fn test_signal_name_present_in_output() {
        let src = full_pipeline(
            "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
        );
        assert!(src.source.contains("health_changed"));
    }

    #[test]
    fn test_signal_params_typed() {
        let src = full_pipeline(
            "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
        );
        assert!(src.source.contains("old_val: i64"));
        assert!(src.source.contains("new_val: i64"));
    }

    #[test]
    fn test_signal_no_params_emitted() {
        let src = full_pipeline("extends Node\nsignal died()\n");
        assert!(src.source.contains("died"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — enum declarations
// ─────────────────────────────────────────────────────────────────────────────

mod generate_enums {
    use super::*;

    #[test]
    fn test_enum_declaration_emitted() {
        let src = full_pipeline(
            "extends Node\nenum Direction { NORTH, SOUTH, EAST, WEST }\n"
        );
        assert!(src.source.contains("Direction"), "enum name must appear in output");
        assert!(src.source.contains("NORTH"), "at least one variant must appear in output");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — const declarations
// ─────────────────────────────────────────────────────────────────────────────

mod generate_consts {
    use super::*;

    #[test]
    fn test_const_declaration_emitted() {
        let src = full_pipeline("extends Node\nconst MAX_HEALTH = 100\n");
        assert!(src.source.contains("MAX_HEALTH"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — built-in call mapping
// ─────────────────────────────────────────────────────────────────────────────

mod generate_calls {
    use super::*;

    #[test]
    fn test_print_maps_to_godot_print_macro() {
        let src = full_pipeline(
            "extends Node\nfunc _ready():\n    print(\"hello\")\n"
        );
        assert!(src.source.contains("godot_print!"));
    }

    #[test]
    fn test_print_raw_call_not_in_output() {
        let src = full_pipeline(
            "extends Node\nfunc _ready():\n    print(\"hello\")\n"
        );
        // The GDScript `print("hello")` call must be replaced, not emitted verbatim
        assert!(!src.source.contains("print(\"hello\")"));
    }

    #[test]
    fn test_get_node_call_mapped_via_method_map() {
        // get_node() is a node self-method; api_map.map_method_call() handles it
        let src = full_pipeline(
            "extends Node\nfunc _ready():\n    var n = get_node(NodePath(\"Label\"))\n"
        );
        // Should not be emitted as a bare GDScript call
        assert!(!src.source.contains("get_node(NodePath("));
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
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — import deduplication
// ─────────────────────────────────────────────────────────────────────────────

mod generate_imports {
    use super::*;

    #[test]
    fn test_imports_deduplicated_on_repeated_print_calls() {
        let src = full_pipeline(
            "extends Node\nfunc _ready():\n    print(\"a\")\n    print(\"b\")\n"
        );
        // Any godot-related import should appear at most once
        let godot_import_count = src.imports.iter()
            .filter(|i| i.contains("godot"))
            .count();
        assert!(godot_import_count <= 1, "duplicate godot import: {:?}", src.imports);
    }

    #[test]
    fn test_into_full_source_imports_appear_before_source_body() {
        // Imports must be positioned before the source body in the combined output
        let src = full_pipeline(
            "extends Node\nfunc _ready():\n    print(\"a\")\n    print(\"b\")\n"
        );
        // Capture import text before consuming src
        let first_import = src.imports.first().cloned();
        let full = src.into_full_source();
        if let Some(import) = first_import {
            let import_pos = full.find(import.as_str()).unwrap();
            // Source body contains the struct or impl — find any landmark from the body
            let body_pos = full.find("fn ready").or_else(|| full.find("struct ")).unwrap();
            assert!(import_pos < body_pos, "imports must appear before source body");
        }
        // If no imports were emitted the test is vacuously satisfied
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — crate_deps
// ─────────────────────────────────────────────────────────────────────────────

mod generate_crate_deps {
    use super::*;

    #[test]
    fn test_crate_deps_empty_for_builtin_types_only() {
        let src = full_pipeline("extends Node\nvar speed: float\n");
        assert!(src.crate_deps.is_empty());
    }

    #[test]
    fn test_crate_deps_populated_for_user_class_field_in_transpile_set() {
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]);
        let registry = ClassRegistry::build(config).unwrap();
        let (tokens, _) = lex("extends Node\nvar target: Enemy\n", PathBuf::from("test.gd"));
        let (ast, _) = parse(&tokens);
        let infer_result = infer(ast, &registry);
        let transpile_names = HashSet::from(["Enemy".to_string()]);
        let (src, errors) = generate(
            &infer_result.file,
            &infer_result.type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &transpile_names,
        );
        assert!(!errors.iter().any(|e| e.is_fatal()));
        assert!(src.crate_deps.contains(&"Enemy".to_string()));
    }

    #[test]
    fn test_crate_deps_excludes_user_class_not_in_transpile_set() {
        // Enemy exists as a user class but is NOT in transpile_names — must be excluded from deps
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]);
        let registry = ClassRegistry::build(config).unwrap();
        let (tokens, _) = lex("extends Node\nvar target: Enemy\n", PathBuf::from("test.gd"));
        let (ast, _) = parse(&tokens);
        let infer_result = infer(ast, &registry);
        let transpile_names: HashSet<String> = HashSet::new(); // Enemy NOT in set
        let (src, _errors) = generate(
            &infer_result.file,
            &infer_result.type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &transpile_names,
        );
        assert!(!src.crate_deps.contains(&"Enemy".to_string()));
    }

    #[test]
    fn test_crate_deps_no_duplicates() {
        // Even if a class is referenced multiple times, it appears only once in crate_deps
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]);
        let registry = ClassRegistry::build(config).unwrap();
        let source = "extends Node\nvar target1: Enemy\nvar target2: Enemy\n";
        let (tokens, _) = lex(source, PathBuf::from("test.gd"));
        let (ast, _) = parse(&tokens);
        let infer_result = infer(ast, &registry);
        let transpile_names = HashSet::from(["Enemy".to_string()]);
        let (src, errors) = generate(
            &infer_result.file,
            &infer_result.type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &transpile_names,
        );
        assert!(!errors.iter().any(|e| e.is_fatal()));
        let enemy_count = src.crate_deps.iter().filter(|d| d.as_str() == "Enemy").count();
        assert_eq!(enemy_count, 1, "Enemy should appear exactly once in crate_deps");
    }

    // NOTE: The following two tests document *future* behaviour. Per the phase 1 spec,
    // crate_deps is populated from field types only. These tests are marked #[ignore]
    // and should be un-ignored when the implementation is extended to scan method signatures.

    #[test]
    #[ignore = "phase 1 only scans field types; un-ignore when method params are included"]
    fn test_crate_deps_populated_from_method_param_type() {
        // func foo(enemy: Enemy) — Enemy in transpile_names → should appear in crate_deps
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]);
        let registry = ClassRegistry::build(config).unwrap();
        let (tokens, _) = lex(
            "extends Node\nfunc foo(enemy: Enemy) -> void:\n    pass\n",
            PathBuf::from("test.gd"),
        );
        let (ast, _) = parse(&tokens);
        let infer_result = infer(ast, &registry);
        let transpile_names = HashSet::from(["Enemy".to_string()]);
        let (src, errors) = generate(
            &infer_result.file,
            &infer_result.type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &transpile_names,
        );
        assert!(!errors.iter().any(|e| e.is_fatal()));
        assert!(
            src.crate_deps.contains(&"Enemy".to_string()),
            "Enemy used as param type should be in crate_deps"
        );
    }

    #[test]
    #[ignore = "phase 1 only scans field types; un-ignore when return types are included"]
    fn test_crate_deps_populated_from_method_return_type() {
        // func get_enemy() -> Enemy — Enemy in transpile_names → should appear in crate_deps
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]);
        let registry = ClassRegistry::build(config).unwrap();
        let (tokens, _) = lex(
            "extends Node\nfunc get_enemy() -> Enemy:\n    pass\n",
            PathBuf::from("test.gd"),
        );
        let (ast, _) = parse(&tokens);
        let infer_result = infer(ast, &registry);
        let transpile_names = HashSet::from(["Enemy".to_string()]);
        let (src, errors) = generate(
            &infer_result.file,
            &infer_result.type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &transpile_names,
        );
        assert!(!errors.iter().any(|e| e.is_fatal()));
        assert!(
            src.crate_deps.contains(&"Enemy".to_string()),
            "Enemy used as return type should be in crate_deps"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// generate() — error contracts
// ─────────────────────────────────────────────────────────────────────────────

mod generate_errors {
    use super::*;

    #[test]
    fn test_unannotated_node_produces_fatal_error() {
        // Build AST without running infer() — all inferred_type slots are None
        let file = parse_only("extends Node\nvar x: int\n");
        let type_env = TypeEnvBuilder::new().build();
        let (_, errors) = generate(
            &file,
            &type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &HashSet::new(),
        );
        assert!(errors.iter().any(|e| e.is_fatal()));
        assert!(matches!(errors[0], CodegenError::UnannotatedNode { .. }));
    }

    #[test]
    fn test_generate_always_returns_generated_source_even_with_fatal_errors() {
        // generate() must always return a GeneratedSource; errors are in the Vec
        let file = parse_only("extends Node\nvar x: int\n");
        let type_env = TypeEnvBuilder::new().build();
        let (src, errors) = generate(
            &file,
            &type_env,
            &RustGdextTypeMap,
            &RustGdextApiMap,
            &HashSet::new(),
        );
        assert!(errors.iter().any(|e| e.is_fatal()));
        // src must still be returned (struct is always present, even if unusable)
        let _ = src;
    }

    #[test]
    fn test_unsupported_construct_error_is_not_fatal() {
        // Direct construction — does not require a specific AST trigger
        let e = CodegenError::UnsupportedConstruct {
            description: "match expression not yet supported".to_string(),
            span: Span::dummy(),
        };
        assert!(!e.is_fatal());
    }

    #[test]
    fn test_unsupported_construct_into_diagnostic_message_contains_description() {
        let e = CodegenError::UnsupportedConstruct {
            description: "lambda not yet supported".to_string(),
            span: Span::dummy(),
        };
        let d = e.into_diagnostic();
        assert!(d.message.contains("lambda") || d.message.contains("not yet supported"));
    }

    #[test]
    fn test_unannotated_node_into_diagnostic_message_contains_description() {
        let e = CodegenError::UnannotatedNode {
            description: "missing type on var x".to_string(),
            span: Span::dummy(),
        };
        let d = e.into_diagnostic();
        assert!(d.message.contains("missing") || d.message.contains("var x"));
    }
}
