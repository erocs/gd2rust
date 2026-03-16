//! Exhaustive unit tests for the `parser` module.
//!
//! Each sub-module targets one area of the public API. Tests are written
//! against the specification in `docs/api/parser.md` and are expected to
//! fail to compile until the implementation exists (TDD / spec-first workflow).

use std::path::PathBuf;
use super::{parse, ParseError};
use crate::lexer::lex;
use crate::ast::{self, Item, StmtKind, ExprKind, BinOp, UnaryOp, AugAssignOp, Annotation, TypeExpr, MatchPattern};
use crate::shared::{Spanned, DiagnosticLevel};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

fn test_file() -> PathBuf {
    PathBuf::from("test.gd")
}

/// Lex + parse `source`; panic on any lex or parse errors.
fn parse_str(source: &str) -> ast::File {
    let (tokens, lex_errs) = lex(source, test_file());
    assert!(lex_errs.is_empty(), "unexpected lex errors: {lex_errs:?}");
    let (file, parse_errs) = parse(&tokens);
    assert!(parse_errs.is_empty(), "unexpected parse errors: {parse_errs:?}");
    file
}

/// Lex + parse `source`; return (file, parse_errors). May have lex errors ignored.
fn parse_recover(source: &str) -> (ast::File, Vec<ParseError>) {
    let (tokens, _lex_errs) = lex(source, test_file());
    parse(&tokens)
}

/// Extract a func from item 0.
fn first_func(source: &str) -> ast::Func {
    let file = parse_str(source);
    file.items[0].as_func().expect("expected Func at item 0").clone()
}

/// Extract a class_var from item 0.
fn first_class_var(source: &str) -> ast::ClassVar {
    let file = parse_str(source);
    file.items[0].as_class_var().expect("expected ClassVar at item 0").clone()
}

/// Extract a signal from item 0.
fn first_signal(source: &str) -> ast::Signal {
    let file = parse_str(source);
    file.items[0].as_signal().expect("expected Signal at item 0").clone()
}

/// Extract an enum from item 0.
fn first_enum(source: &str) -> ast::GdEnum {
    let file = parse_str(source);
    file.items[0].as_enum().expect("expected Enum at item 0").clone()
}

/// Extract a const from item 0.
fn first_const(source: &str) -> ast::Const {
    let file = parse_str(source);
    file.items[0].as_const().expect("expected Const at item 0").clone()
}

/// Extract an inner class from item 0.
fn first_inner_class(source: &str) -> ast::InnerClass {
    let file = parse_str(source);
    file.items[0].as_inner_class().expect("expected InnerClass at item 0").clone()
}

// ─────────────────────────────────────────────────────────────────────────────
// ParseError — derive traits and into_diagnostic
// ─────────────────────────────────────────────────────────────────────────────

mod parse_error_tests {
    use super::*;

    #[test]
    fn test_parse_error_debug() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        let _ = format!("{:?}", errs[0]);
    }

    #[test]
    fn test_parse_error_clone() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        let cloned = errs[0].clone();
        assert_eq!(errs[0], cloned);
    }

    #[test]
    fn test_parse_error_partial_eq() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert_eq!(errs[0], errs[0].clone());
    }

    #[test]
    fn test_parse_error_message_nonempty() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert!(!errs[0].message.is_empty());
    }

    #[test]
    fn test_parse_error_message_contains_expected() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert!(
            errs[0].message.to_lowercase().contains("expected"),
            "error message {:?} should mention 'expected'",
            errs[0].message
        );
    }

    #[test]
    fn test_parse_error_expected_field_nonempty() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert!(!errs[0].expected.is_empty());
    }

    #[test]
    fn test_parse_error_found_field_nonempty() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert!(!errs[0].found.is_empty());
    }

    #[test]
    fn test_parse_error_into_diagnostic_level_is_error() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        let diag = errs[0].clone().into_diagnostic();
        assert_eq!(diag.level, DiagnosticLevel::Error);
    }

    #[test]
    fn test_parse_error_into_diagnostic_message_matches() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        let msg = errs[0].message.clone();
        let diag = errs[0].clone().into_diagnostic();
        assert!(diag.message.contains(&msg) || msg.contains(&diag.message));
    }

    #[test]
    fn test_parse_error_span_has_test_file() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert_eq!(errs[0].span.file, test_file());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// parse() — top-level contract
// ─────────────────────────────────────────────────────────────────────────────

mod contract_tests {
    use super::*;

    #[test]
    fn test_parse_empty_source_no_errors() {
        let (tokens, _) = lex("", test_file());
        let (file, errs) = parse(&tokens);
        assert!(errs.is_empty());
        assert!(file.items.is_empty());
    }

    #[test]
    fn test_parse_always_returns_file_on_error() {
        // Missing colon — error but file is returned
        let (file, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        let _ = file; // did not panic
    }

    #[test]
    fn test_parse_partial_file_on_error_has_item() {
        let (file, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
        assert_eq!(file.items.len(), 1, "partial parse should still include the function");
    }

    #[test]
    fn test_parse_tokens_must_end_with_eof() {
        // Verify that a properly lexed stream (ends with Eof) parses cleanly
        let (tokens, _) = lex("pass\n", test_file());
        assert!(!tokens.is_empty());
        // last token kind should be Eof — just confirm parse doesn't panic
        let (_, _) = parse(&tokens);
    }

    #[test]
    fn test_parse_file_span_has_test_file() {
        let file = parse_str("extends Node\n");
        assert_eq!(file.span.file, test_file());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// File-level: class_name / extends
// ─────────────────────────────────────────────────────────────────────────────

mod file_header_tests {
    use super::*;

    #[test]
    fn test_parse_extends_simple() {
        let file = parse_str("extends Node2D\n");
        assert_eq!(
            file.extends.as_ref().map(|s| s.value.as_str()),
            Some("Node2D")
        );
    }

    #[test]
    fn test_parse_extends_base_class() {
        let file = parse_str("extends CharacterBody2D\n");
        assert_eq!(
            file.extends.as_ref().map(|s| s.value.as_str()),
            Some("CharacterBody2D")
        );
    }

    #[test]
    fn test_parse_no_extends_is_none() {
        let file = parse_str("var x: int\n");
        assert!(file.extends.is_none());
    }

    #[test]
    fn test_parse_class_name() {
        let file = parse_str("class_name MyPlayer\n");
        assert_eq!(
            file.class_name.as_ref().map(|s| s.value.as_str()),
            Some("MyPlayer")
        );
    }

    #[test]
    fn test_parse_no_class_name_is_none() {
        let file = parse_str("extends Node\n");
        assert!(file.class_name.is_none());
    }

    #[test]
    fn test_parse_class_name_and_extends() {
        let file = parse_str("class_name Player\nextends CharacterBody2D\n");
        assert_eq!(
            file.class_name.as_ref().map(|s| s.value.as_str()),
            Some("Player")
        );
        assert_eq!(
            file.extends.as_ref().map(|s| s.value.as_str()),
            Some("CharacterBody2D")
        );
    }

    #[test]
    fn test_parse_empty_file_has_no_items() {
        let file = parse_str("");
        assert!(file.items.is_empty());
        assert!(file.class_name.is_none());
        assert!(file.extends.is_none());
    }

    #[test]
    fn test_parse_multiple_items_count() {
        let file = parse_str(
            "var x: int\nvar y: float\nfunc f():\n    pass\n",
        );
        assert_eq!(file.items.len(), 3);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassVar
// ─────────────────────────────────────────────────────────────────────────────

mod class_var_tests {
    use super::*;

    #[test]
    fn test_class_var_name() {
        let cv = first_class_var("var speed: float\n");
        assert_eq!(cv.name.value, "speed");
    }

    #[test]
    fn test_class_var_typed() {
        let cv = first_class_var("var hp: int\n");
        assert!(matches!(
            cv.type_hint,
            Some(TypeExpr::Named(ref s)) if s.value == "int"
        ));
    }

    #[test]
    fn test_class_var_untyped_no_hint() {
        let cv = first_class_var("var foo\n");
        assert!(cv.type_hint.is_none());
    }

    #[test]
    fn test_class_var_with_default_value() {
        let cv = first_class_var("var speed: float = 200.0\n");
        assert!(cv.default_value.is_some());
        let init = cv.default_value.unwrap();
        assert!(matches!(init.kind, ExprKind::FloatLit(v) if (v - 200.0).abs() < f64::EPSILON));
    }

    #[test]
    fn test_class_var_no_default_value() {
        let cv = first_class_var("var hp: int\n");
        assert!(cv.default_value.is_none());
    }

    #[test]
    fn test_class_var_inferred_type_is_none_after_parse() {
        let cv = first_class_var("var hp: int\n");
        assert!(cv.inferred_type.is_none());
    }

    #[test]
    fn test_class_var_no_annotations_by_default() {
        let cv = first_class_var("var x: int\n");
        assert!(cv.annotations.is_empty());
    }

    #[test]
    fn test_class_var_parameterized_type() {
        let cv = first_class_var("var items: Array[int]\n");
        assert!(matches!(
            cv.type_hint,
            Some(TypeExpr::Parameterized(ref name, ref params))
                if name.value == "Array" && params.len() == 1
        ));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Annotations
// ─────────────────────────────────────────────────────────────────────────────

mod annotation_tests {
    use super::*;

    #[test]
    fn test_annotation_export() {
        let cv = first_class_var("@export var speed: float = 200.0\n");
        assert!(cv.annotations.contains(&Annotation::Export));
    }

    #[test]
    fn test_annotation_onready() {
        let cv = first_class_var("@onready var label: Label\n");
        assert!(cv.annotations.contains(&Annotation::OnReady));
    }

    #[test]
    fn test_annotation_tool_on_file() {
        // @tool appears as a file-level annotation; verify it appears in items
        // or that the parser handles it gracefully without error
        let file = parse_str("@tool\nextends Node\n");
        // No items required — just confirm it parses without panic/error
        let _ = file;
    }

    #[test]
    fn test_annotation_export_range() {
        let cv = first_class_var("@export_range(0, 100, 1) var health: float\n");
        let has_range = cv.annotations.iter().any(|a| {
            matches!(a, Annotation::ExportRange { .. })
        });
        assert!(has_range, "expected ExportRange annotation");
    }

    #[test]
    fn test_annotation_export_range_min_max() {
        let cv = first_class_var("@export_range(0.0, 50.0) var speed: float\n");
        for ann in &cv.annotations {
            if let Annotation::ExportRange { min, max, step } = ann {
                assert!((*min - 0.0).abs() < f64::EPSILON);
                assert!((*max - 50.0).abs() < f64::EPSILON);
                assert!(step.is_none());
                return;
            }
        }
        panic!("ExportRange annotation not found");
    }

    #[test]
    fn test_annotation_export_range_with_step() {
        let cv = first_class_var("@export_range(0, 100, 5) var val: int\n");
        for ann in &cv.annotations {
            if let Annotation::ExportRange { min: _, max: _, step } = ann {
                assert!(step.is_some());
                return;
            }
        }
        panic!("ExportRange annotation not found");
    }

    #[test]
    fn test_annotation_export_enum() {
        let cv = first_class_var("@export_enum(\"A\", \"B\", \"C\") var mode: int\n");
        let has_export_enum = cv.annotations.iter().any(|a| {
            matches!(a, Annotation::ExportEnum { variants } if variants.len() == 3)
        });
        assert!(has_export_enum, "expected ExportEnum with 3 variants");
    }

    #[test]
    fn test_annotation_warning_ignore() {
        let cv = first_class_var("@warning_ignore(\"unused_variable\") var _x: int\n");
        let has_wi = cv.annotations.iter().any(|a| {
            matches!(a, Annotation::WarningIgnore(_))
        });
        assert!(has_wi, "expected WarningIgnore annotation");
    }

    #[test]
    fn test_annotation_unknown_stored() {
        // An annotation not in the known set should be stored as Unknown
        let cv = first_class_var("@some_future_annotation var x: int\n");
        let has_unknown = cv.annotations.iter().any(|a| {
            matches!(a, Annotation::Unknown { name, .. } if name == "some_future_annotation")
        });
        assert!(has_unknown, "expected Unknown annotation");
    }

    #[test]
    fn test_multiple_annotations() {
        let cv = first_class_var("@export\n@onready\nvar label: Label\n");
        assert!(cv.annotations.contains(&Annotation::Export));
        assert!(cv.annotations.contains(&Annotation::OnReady));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Func
// ─────────────────────────────────────────────────────────────────────────────

mod func_tests {
    use super::*;

    #[test]
    fn test_func_name() {
        let f = first_func("func take_damage():\n    pass\n");
        assert_eq!(f.name.value, "take_damage");
    }

    #[test]
    fn test_func_no_params() {
        let f = first_func("func ready():\n    pass\n");
        assert!(f.params.is_empty());
    }

    #[test]
    fn test_func_one_typed_param() {
        let f = first_func("func take_damage(amount: int):\n    pass\n");
        assert_eq!(f.params.len(), 1);
        assert_eq!(f.params[0].name.value, "amount");
        assert!(matches!(
            f.params[0].type_hint,
            Some(TypeExpr::Named(ref s)) if s.value == "int"
        ));
    }

    #[test]
    fn test_func_multiple_typed_params() {
        let f = first_func("func lerp(a: float, b: float, t: float):\n    pass\n");
        assert_eq!(f.params.len(), 3);
    }

    #[test]
    fn test_func_untyped_param() {
        let f = first_func("func process(delta):\n    pass\n");
        assert_eq!(f.params.len(), 1);
        assert!(f.params[0].type_hint.is_none());
    }

    #[test]
    fn test_func_param_with_default() {
        let f = first_func("func greet(msg: String = \"hello\"):\n    pass\n");
        assert!(f.params[0].default_value.is_some());
    }

    #[test]
    fn test_func_param_typed_default_int() {
        // func f(x: int = 5) — typed parameter with default int literal
        let f = first_func("func f(x: int = 5):\n    pass\n");
        let default_val = f.params[0].default_value.as_ref().expect("default_value should be Some");
        assert!(matches!(default_val.kind, ExprKind::IntLit(5)));
    }

    #[test]
    fn test_func_param_inferred_default_string() {
        // func f(y := "hello") — walrus-style inferred parameter with default
        let f = first_func("func f(y := \"hello\"):\n    pass\n");
        let default_val = f.params[0].default_value.as_ref().expect("default_value should be Some");
        assert!(matches!(default_val.kind, ExprKind::StringLit(ref s) if s == "hello"));
    }

    #[test]
    fn test_func_mixed_typed_and_inferred_defaults() {
        // func f(x: int = 5, y := "hello") — both forms in one signature
        let f = first_func("func f(x: int = 5, y := \"hello\"):\n    pass\n");
        assert_eq!(f.params.len(), 2);
        assert!(f.params[0].default_value.is_some(), "x should have a default");
        assert!(f.params[1].default_value.is_some(), "y should have a default");
    }

    #[test]
    fn test_func_return_type_void() {
        let f = first_func("func reset() -> void:\n    pass\n");
        assert!(matches!(
            f.return_type,
            Some(TypeExpr::Named(ref s)) if s.value == "void"
        ));
    }

    #[test]
    fn test_func_return_type_named() {
        let f = first_func("func get_hp() -> int:\n    return 100\n");
        assert!(matches!(
            f.return_type,
            Some(TypeExpr::Named(ref s)) if s.value == "int"
        ));
    }

    #[test]
    fn test_func_no_return_type() {
        let f = first_func("func process(delta):\n    pass\n");
        assert!(f.return_type.is_none());
    }

    #[test]
    fn test_func_is_static_false_by_default() {
        let f = first_func("func foo():\n    pass\n");
        assert!(!f.is_static);
    }

    #[test]
    fn test_func_is_static_true() {
        let f = first_func("static func create() -> Node:\n    pass\n");
        assert!(f.is_static);
    }

    #[test]
    fn test_func_is_coroutine_false_without_await() {
        let f = first_func("func foo():\n    pass\n");
        assert!(!f.is_coroutine);
    }

    #[test]
    fn test_func_is_coroutine_false_when_await_only_in_nested_lambda() {
        // await inside a nested lambda must NOT set is_coroutine on the outer func.
        // Each Func node tracks only awaits in its own body.
        let f = first_func(
            "func outer():\n    var fn := func():\n        await some_signal\n    fn.call()\n",
        );
        assert!(
            !f.is_coroutine,
            "outer func should NOT be marked coroutine — await belongs to the nested lambda",
        );
    }

    #[test]
    fn test_func_is_coroutine_true_with_await_direct() {
        let f = first_func("func fetch():\n    await some_signal\n");
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_func_is_coroutine_true_with_await_in_if() {
        let f = first_func(
            "func foo(cond: bool):\n    if cond:\n        await some_signal\n",
        );
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_func_is_coroutine_true_with_await_in_while() {
        let f = first_func(
            "func loop():\n    while true:\n        await get_tree().process_frame\n",
        );
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_func_is_coroutine_true_with_await_in_for() {
        let f = first_func(
            "func load_all(items: Array):\n    for item in items:\n        await item.load()\n",
        );
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_func_is_virtual_false_after_parse() {
        let f = first_func("func _ready():\n    pass\n");
        assert!(!f.is_virtual);
    }

    #[test]
    fn test_func_virtual_trait_none_after_parse() {
        let f = first_func("func _ready():\n    pass\n");
        assert!(f.virtual_trait.is_none());
    }

    #[test]
    fn test_func_inferred_return_type_none_after_parse() {
        let f = first_func("func foo() -> int:\n    return 1\n");
        assert!(f.inferred_return_type.is_none());
    }

    #[test]
    fn test_func_param_inferred_type_none_after_parse() {
        let f = first_func("func foo(x: int):\n    pass\n");
        assert!(f.params[0].inferred_type.is_none());
    }

    #[test]
    fn test_func_body_pass() {
        let f = first_func("func foo():\n    pass\n");
        assert_eq!(f.body.len(), 1);
        assert!(matches!(f.body[0].kind, StmtKind::Pass));
    }

    #[test]
    fn test_func_signature() {
        let f = first_func("func take_damage(amount: int) -> void:\n    pass\n");
        assert_eq!(f.name.value, "take_damage");
        assert_eq!(f.params.len(), 1);
        assert_eq!(f.params[0].name.value, "amount");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Signal
// ─────────────────────────────────────────────────────────────────────────────

mod signal_tests {
    use super::*;

    #[test]
    fn test_signal_name() {
        let sig = first_signal("signal health_changed\n");
        assert_eq!(sig.name.value, "health_changed");
    }

    #[test]
    fn test_signal_no_params() {
        let sig = first_signal("signal fired\n");
        assert!(sig.params.is_empty());
    }

    #[test]
    fn test_signal_with_params() {
        let sig = first_signal("signal health_changed(old_val: int, new_val: int)\n");
        assert_eq!(sig.params.len(), 2);
        assert_eq!(sig.params[0].name.value, "old_val");
        assert_eq!(sig.params[1].name.value, "new_val");
    }

    #[test]
    fn test_signal_param_type_hint() {
        let sig = first_signal("signal health_changed(amount: float)\n");
        assert!(matches!(
            sig.params[0].type_hint,
            Some(TypeExpr::Named(ref s)) if s.value == "float"
        ));
    }

    #[test]
    fn test_signal_param_no_type_hint() {
        let sig = first_signal("signal changed(value)\n");
        assert!(sig.params[0].type_hint.is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// GdEnum
// ─────────────────────────────────────────────────────────────────────────────

mod enum_tests {
    use super::*;

    #[test]
    fn test_enum_name() {
        let e = first_enum("enum State { IDLE, RUN, JUMP }\n");
        assert_eq!(e.name.value, "State");
    }

    #[test]
    fn test_enum_variant_count() {
        let e = first_enum("enum State { IDLE, RUN, JUMP }\n");
        assert_eq!(e.variants.len(), 3);
    }

    #[test]
    fn test_enum_variant_names() {
        let e = first_enum("enum Color { RED, GREEN, BLUE }\n");
        assert_eq!(e.variants[0].name.value, "RED");
        assert_eq!(e.variants[1].name.value, "GREEN");
        assert_eq!(e.variants[2].name.value, "BLUE");
    }

    #[test]
    fn test_enum_variant_auto_value_is_none() {
        let e = first_enum("enum State { IDLE, RUN }\n");
        assert!(e.variants[0].explicit_value.is_none());
        assert!(e.variants[1].explicit_value.is_none());
    }

    #[test]
    fn test_enum_variant_explicit_value() {
        let e = first_enum("enum Code { OK = 0, FAIL = 1 }\n");
        assert_eq!(e.variants[0].explicit_value, Some(0));
        assert_eq!(e.variants[1].explicit_value, Some(1));
    }

    #[test]
    fn test_enum_variant_mixed_explicit_auto() {
        let e = first_enum("enum Flags { A = 1, B, C = 4 }\n");
        assert_eq!(e.variants[0].explicit_value, Some(1));
        assert!(e.variants[1].explicit_value.is_none());
        assert_eq!(e.variants[2].explicit_value, Some(4));
    }

    #[test]
    fn test_enum_single_variant() {
        let e = first_enum("enum Singleton { ONLY }\n");
        assert_eq!(e.variants.len(), 1);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Const
// ─────────────────────────────────────────────────────────────────────────────

mod const_tests {
    use super::*;

    #[test]
    fn test_const_name() {
        let c = first_const("const MAX_HP: int = 100\n");
        assert_eq!(c.name.value, "MAX_HP");
    }

    #[test]
    fn test_const_typed() {
        let c = first_const("const SPEED: float = 200.0\n");
        assert!(matches!(
            c.type_hint,
            Some(TypeExpr::Named(ref s)) if s.value == "float"
        ));
    }

    #[test]
    fn test_const_untyped() {
        let c = first_const("const MAX = 42\n");
        assert!(c.type_hint.is_none());
    }

    #[test]
    fn test_const_int_value() {
        let c = first_const("const MAX_HP = 100\n");
        assert!(matches!(c.value.kind, ExprKind::IntLit(100)));
    }

    #[test]
    fn test_const_string_value() {
        let c = first_const("const LABEL = \"hello\"\n");
        assert!(matches!(c.value.kind, ExprKind::StringLit(ref s) if s == "hello"));
    }

    #[test]
    fn test_const_inferred_type_none_after_parse() {
        let c = first_const("const X: int = 1\n");
        assert!(c.inferred_type.is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// InnerClass
// ─────────────────────────────────────────────────────────────────────────────

mod inner_class_tests {
    use super::*;

    #[test]
    fn test_inner_class_name() {
        let ic = first_inner_class("class Bullet:\n    var speed: float\n");
        assert_eq!(ic.name.value, "Bullet");
    }

    #[test]
    fn test_inner_class_no_extends() {
        let ic = first_inner_class("class Data:\n    var x: int\n");
        assert!(ic.extends.is_none());
    }

    #[test]
    fn test_inner_class_with_extends() {
        let ic = first_inner_class("class Bullet extends Area2D:\n    var speed: float\n");
        assert_eq!(
            ic.extends.as_ref().map(|s| s.value.as_str()),
            Some("Area2D")
        );
    }

    #[test]
    fn test_inner_class_items() {
        let ic = first_inner_class(
            "class Data:\n    var x: int\n    func get_x() -> int:\n        return self.x\n",
        );
        assert_eq!(ic.items.len(), 2);
    }

    #[test]
    fn test_inner_class_empty_body() {
        let ic = first_inner_class("class Empty:\n    pass\n");
        assert!(ic.items.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeExpr
// ─────────────────────────────────────────────────────────────────────────────

mod type_expr_tests {
    use super::*;

    #[test]
    fn test_type_expr_named_int() {
        let f = first_func("func f(x: int):\n    pass\n");
        let hint = f.params[0].type_hint.as_ref().unwrap();
        assert_eq!(hint.name(), "int");
    }

    #[test]
    fn test_type_expr_named_class() {
        let f = first_func("func f(n: Node2D):\n    pass\n");
        let hint = f.params[0].type_hint.as_ref().unwrap();
        assert_eq!(hint.name(), "Node2D");
    }

    #[test]
    fn test_type_expr_parameterized_array_int() {
        let cv = first_class_var("var items: Array[int]\n");
        let hint = cv.type_hint.as_ref().unwrap();
        assert!(matches!(hint, TypeExpr::Parameterized(ref name, ref params)
            if name.value == "Array" && params.len() == 1
        ));
        if let TypeExpr::Parameterized(_, params) = hint {
            assert!(matches!(&params[0], TypeExpr::Named(ref s) if s.value == "int"));
        }
    }

    #[test]
    fn test_type_expr_named_span_is_set() {
        let f = first_func("func f(x: int):\n    pass\n");
        let hint = f.params[0].type_hint.as_ref().unwrap();
        // span should have the test file
        assert_eq!(hint.span().file, test_file());
    }

    #[test]
    fn test_type_expr_nested_parameterized_array_of_array() {
        // Array[Array[int]] should produce Parameterized("Array", [Parameterized("Array", [Named("int")])])
        let cv = first_class_var("var grid: Array[Array[int]]\n");
        let hint = cv.type_hint.as_ref().unwrap();
        match hint {
            TypeExpr::Parameterized(outer_name, outer_params) => {
                assert_eq!(outer_name.value, "Array");
                assert_eq!(outer_params.len(), 1);
                match &outer_params[0] {
                    TypeExpr::Parameterized(inner_name, inner_params) => {
                        assert_eq!(inner_name.value, "Array");
                        assert_eq!(inner_params.len(), 1);
                        assert!(
                            matches!(&inner_params[0], TypeExpr::Named(ref s) if s.value == "int"),
                            "innermost type should be Named(int)",
                        );
                    }
                    _ => panic!("expected inner Parameterized type"),
                }
            }
            _ => panic!("expected outer Parameterized type"),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Statements
// ─────────────────────────────────────────────────────────────────────────────

mod stmt_tests {
    use super::*;

    fn body(source: &str) -> Vec<ast::Stmt> {
        first_func(source).body
    }

    // ── Pass / Break / Continue ──────────────────────────────────────────────

    #[test]
    fn test_stmt_pass() {
        let stmts = body("func f():\n    pass\n");
        assert!(matches!(stmts[0].kind, StmtKind::Pass));
    }

    #[test]
    fn test_stmt_break_in_while() {
        let f = first_func("func f():\n    while true:\n        break\n");
        let while_stmt = match &f.body[0].kind {
            StmtKind::While(w) => w,
            _ => panic!("expected While"),
        };
        assert!(matches!(while_stmt.body[0].kind, StmtKind::Break));
    }

    #[test]
    fn test_stmt_continue_in_for() {
        let f = first_func("func f(arr: Array):\n    for x in arr:\n        continue\n");
        let for_stmt = match &f.body[0].kind {
            StmtKind::For(s) => s,
            _ => panic!("expected For"),
        };
        assert!(matches!(for_stmt.body[0].kind, StmtKind::Continue));
    }

    // ── Return ───────────────────────────────────────────────────────────────

    #[test]
    fn test_stmt_return_void() {
        let stmts = body("func f():\n    return\n");
        assert!(matches!(stmts[0].kind, StmtKind::Return(None)));
    }

    #[test]
    fn test_stmt_return_value() {
        let stmts = body("func f() -> int:\n    return 42\n");
        match &stmts[0].kind {
            StmtKind::Return(Some(expr)) => {
                assert!(matches!(expr.kind, ExprKind::IntLit(42)));
            }
            _ => panic!("expected Return(Some(_))"),
        }
    }

    // ── VarDecl ──────────────────────────────────────────────────────────────

    #[test]
    fn test_var_decl_name() {
        let stmts = body("func f():\n    var x: int = 0\n");
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => assert_eq!(v.name.value, "x"),
            _ => panic!("expected VarDecl"),
        }
    }

    #[test]
    fn test_var_decl_typed() {
        let stmts = body("func f():\n    var x: int = 0\n");
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => {
                assert!(matches!(v.type_hint, Some(TypeExpr::Named(ref s)) if s.value == "int"))
            }
            _ => panic!("expected VarDecl"),
        }
    }

    #[test]
    fn test_var_decl_with_initializer() {
        let stmts = body("func f():\n    var n: int = 5\n");
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => {
                assert!(v.initializer.is_some());
                assert!(!v.is_inferred);
            }
            _ => panic!("expected VarDecl"),
        }
    }

    #[test]
    fn test_var_decl_inferred_walrus() {
        let stmts = body("func f():\n    var x := 42\n");
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => {
                assert!(v.is_inferred);
                assert!(v.initializer.is_some());
            }
            _ => panic!("expected VarDecl"),
        }
    }

    #[test]
    fn test_var_decl_no_initializer() {
        let stmts = body("func f():\n    var x: int\n");
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => {
                assert!(v.initializer.is_none());
                assert!(!v.is_inferred);
            }
            _ => panic!("expected VarDecl"),
        }
    }

    #[test]
    fn test_var_decl_inferred_type_none_after_parse() {
        let stmts = body("func f():\n    var x := 1\n");
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => assert!(v.inferred_type.is_none()),
            _ => panic!("expected VarDecl"),
        }
    }

    // ── Assign ───────────────────────────────────────────────────────────────

    #[test]
    fn test_assign_simple() {
        let stmts = body("func f():\n    x = 1\n");
        match &stmts[0].kind {
            StmtKind::Assign(a) => {
                assert!(matches!(a.target.kind, ExprKind::Name(ref n) if n == "x"));
                assert!(matches!(a.value.kind, ExprKind::IntLit(1)));
            }
            _ => panic!("expected Assign"),
        }
    }

    #[test]
    fn test_assign_attribute() {
        let stmts = body("func f():\n    self.hp = 50\n");
        match &stmts[0].kind {
            StmtKind::Assign(a) => {
                assert!(matches!(a.target.kind, ExprKind::Attribute(_, _)));
            }
            _ => panic!("expected Assign"),
        }
    }

    // ── AugAssign ────────────────────────────────────────────────────────────

    #[test]
    fn test_augassign_add() {
        let stmts = body("func f():\n    x += 1\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Add),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_sub() {
        let stmts = body("func f():\n    x -= 1\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Sub),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_mul() {
        let stmts = body("func f():\n    x *= 2\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Mul),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_div() {
        let stmts = body("func f():\n    x /= 2\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Div),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_mod() {
        let stmts = body("func f():\n    x %= 3\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::Mod),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_bitand() {
        let stmts = body("func f():\n    x &= 0xFF\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::BitAnd),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_bitor() {
        let stmts = body("func f():\n    x |= 0x01\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::BitOr),
            _ => panic!("expected AugAssign"),
        }
    }

    #[test]
    fn test_augassign_bitxor() {
        let stmts = body("func f():\n    x ^= 0x10\n");
        match &stmts[0].kind {
            StmtKind::AugAssign(a) => assert_eq!(a.op, AugAssignOp::BitXor),
            _ => panic!("expected AugAssign"),
        }
    }

    // ── If / Elif / Else ─────────────────────────────────────────────────────

    #[test]
    fn test_if_simple() {
        let stmts = body("func f(a: bool):\n    if a:\n        pass\n");
        match &stmts[0].kind {
            StmtKind::If(s) => {
                assert!(s.elif_branches.is_empty());
                assert!(s.else_body.is_none());
            }
            _ => panic!("expected If"),
        }
    }

    #[test]
    fn test_if_elif_else() {
        let stmts = body(
            "func f(a: bool, b: bool):\n    if a:\n        pass\n    elif b:\n        pass\n    else:\n        pass\n",
        );
        match &stmts[0].kind {
            StmtKind::If(s) => {
                assert_eq!(s.elif_branches.len(), 1);
                assert!(s.else_body.is_some());
            }
            _ => panic!("expected If"),
        }
    }

    #[test]
    fn test_if_multiple_elif() {
        let stmts = body(
            "func f(x: int):\n    if x == 1:\n        pass\n    elif x == 2:\n        pass\n    elif x == 3:\n        pass\n",
        );
        match &stmts[0].kind {
            StmtKind::If(s) => assert_eq!(s.elif_branches.len(), 2),
            _ => panic!("expected If"),
        }
    }

    #[test]
    fn test_if_then_body() {
        let stmts = body(
            "func f(a: bool):\n    if a:\n        var x := 1\n        var y := 2\n",
        );
        match &stmts[0].kind {
            StmtKind::If(s) => assert_eq!(s.then_body.len(), 2),
            _ => panic!("expected If"),
        }
    }

    // ── For ──────────────────────────────────────────────────────────────────

    #[test]
    fn test_for_variable_name() {
        let stmts = body("func f(arr: Array):\n    for item in arr:\n        pass\n");
        match &stmts[0].kind {
            StmtKind::For(s) => assert_eq!(s.variable.value, "item"),
            _ => panic!("expected For"),
        }
    }

    #[test]
    fn test_for_no_type_hint() {
        let stmts = body("func f(arr: Array):\n    for x in arr:\n        pass\n");
        match &stmts[0].kind {
            StmtKind::For(s) => assert!(s.type_hint.is_none()),
            _ => panic!("expected For"),
        }
    }

    #[test]
    fn test_for_with_type_hint() {
        let stmts = body("func f(arr: Array):\n    for x: int in arr:\n        pass\n");
        match &stmts[0].kind {
            StmtKind::For(s) => {
                assert!(matches!(
                    s.type_hint,
                    Some(TypeExpr::Named(ref t)) if t.value == "int"
                ));
            }
            _ => panic!("expected For"),
        }
    }

    #[test]
    fn test_for_iterable_is_name() {
        let stmts = body("func f(items: Array):\n    for x in items:\n        pass\n");
        match &stmts[0].kind {
            StmtKind::For(s) => {
                assert!(matches!(s.iterable.kind, ExprKind::Name(ref n) if n == "items"));
            }
            _ => panic!("expected For"),
        }
    }

    // ── While ────────────────────────────────────────────────────────────────

    #[test]
    fn test_while_condition() {
        let stmts = body("func f():\n    while true:\n        pass\n");
        match &stmts[0].kind {
            StmtKind::While(s) => {
                assert!(matches!(s.condition.kind, ExprKind::BoolLit(true)));
            }
            _ => panic!("expected While"),
        }
    }

    #[test]
    fn test_while_body() {
        let stmts = body("func f():\n    while true:\n        pass\n        break\n");
        match &stmts[0].kind {
            StmtKind::While(s) => assert_eq!(s.body.len(), 2),
            _ => panic!("expected While"),
        }
    }

    // ── Match ────────────────────────────────────────────────────────────────

    #[test]
    fn test_match_value() {
        let stmts = body("func f(state: int):\n    match state:\n        _:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(matches!(s.value.kind, ExprKind::Name(ref n) if n == "state"));
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_wildcard_pattern() {
        let stmts = body("func f(x: int):\n    match x:\n        _:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(matches!(s.arms[0].pattern, MatchPattern::Wildcard));
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_literal_pattern_int() {
        let stmts = body("func f(x: int):\n    match x:\n        1:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(matches!(
                    s.arms[0].pattern,
                    MatchPattern::Literal(ref e) if matches!(e.kind, ExprKind::IntLit(1))
                ));
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_binding_pattern() {
        let stmts = body("func f(x: int):\n    match x:\n        n:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(matches!(
                    s.arms[0].pattern,
                    MatchPattern::Binding { ref name, .. } if name.value == "n"
                ));
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_binding_inferred_type_none_after_parse() {
        let stmts = body("func f(x: int):\n    match x:\n        n:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                if let MatchPattern::Binding { inferred_type, .. } = &s.arms[0].pattern {
                    assert!(inferred_type.is_none());
                } else {
                    panic!("expected Binding pattern");
                }
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_array_pattern() {
        let stmts = body("func f(x: Array):\n    match x:\n        [a, b]:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(matches!(
                    s.arms[0].pattern,
                    MatchPattern::Array(ref elems) if elems.len() == 2
                ));
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_alternative_pattern() {
        let stmts = body("func f(x: int):\n    match x:\n        1, 2, 3:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(matches!(
                    s.arms[0].pattern,
                    MatchPattern::Alternative(ref alts) if alts.len() == 3
                ));
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_guard() {
        let stmts = body(
            "func f(x: int):\n    match x:\n        n when n > 0:\n            pass\n",
        );
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(s.arms[0].guard.is_some());
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_no_guard() {
        let stmts = body("func f(x: int):\n    match x:\n        _:\n            pass\n");
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                assert!(s.arms[0].guard.is_none());
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_multiple_arms() {
        let stmts = body(
            "func f(x: int):\n    match x:\n        1:\n            pass\n        2:\n            pass\n        _:\n            pass\n",
        );
        match &stmts[0].kind {
            StmtKind::Match(s) => assert_eq!(s.arms.len(), 3),
            _ => panic!("expected Match"),
        }
    }

    // ── Match EnumVariant pattern ─────────────────────────────────────────────

    #[test]
    fn test_match_enum_variant_pattern_fields() {
        // State.IDLE — parser must split into enum_name="State" and variant="IDLE"
        let stmts = body(
            "func f(x: int):\n    match x:\n        State.IDLE:\n            pass\n",
        );
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                if let MatchPattern::EnumVariant { enum_name, variant } = &s.arms[0].pattern {
                    assert_eq!(enum_name.value, "State");
                    assert_eq!(variant.value, "IDLE");
                } else {
                    panic!("expected EnumVariant pattern, got {:?}", s.arms[0].pattern);
                }
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_enum_variant_enum_name_span_is_set() {
        let stmts = body(
            "func f(x: int):\n    match x:\n        Color.RED:\n            pass\n",
        );
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                if let MatchPattern::EnumVariant { enum_name, .. } = &s.arms[0].pattern {
                    assert_eq!(enum_name.span.file, test_file());
                } else {
                    panic!("expected EnumVariant");
                }
            }
            _ => panic!("expected Match"),
        }
    }

    // ── Match Rest pattern ────────────────────────────────────────────────────

    #[test]
    fn test_match_array_with_rest_pattern() {
        // [first, ..] — any array starting with one element
        let stmts = body(
            "func f(arr: Array):\n    match arr:\n        [first, ..]:\n            pass\n",
        );
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                if let MatchPattern::Array(pats) = &s.arms[0].pattern {
                    assert_eq!(pats.len(), 2);
                    assert!(matches!(pats[1], MatchPattern::Rest));
                } else {
                    panic!("expected Array pattern");
                }
            }
            _ => panic!("expected Match"),
        }
    }

    #[test]
    fn test_match_array_rest_only() {
        // [..] — matches any array regardless of length
        let stmts = body(
            "func f(arr: Array):\n    match arr:\n        [..]:\n            pass\n",
        );
        match &stmts[0].kind {
            StmtKind::Match(s) => {
                if let MatchPattern::Array(pats) = &s.arms[0].pattern {
                    assert_eq!(pats.len(), 1);
                    assert!(matches!(pats[0], MatchPattern::Rest));
                } else {
                    panic!("expected Array pattern");
                }
            }
            _ => panic!("expected Match"),
        }
    }

    // ── ExprStmt ─────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_stmt_call() {
        let stmts = body("func f():\n    print(\"hi\")\n");
        match &stmts[0].kind {
            StmtKind::ExprStmt(e) => {
                assert!(matches!(e.kind, ExprKind::Call { .. }));
            }
            _ => panic!("expected ExprStmt"),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Expressions
// ─────────────────────────────────────────────────────────────────────────────

mod expr_tests {
    use super::*;

    fn first_expr(func_source: &str) -> ast::Expr {
        let f = first_func(func_source);
        match &f.body[0].kind {
            StmtKind::Return(Some(e)) => e.clone(),
            StmtKind::ExprStmt(e) => e.clone(),
            StmtKind::VarDecl(v) => v.initializer.clone().expect("no initializer"),
            StmtKind::Assign(a) => a.value.clone(),
            _ => panic!("unexpected stmt kind: {:?}", f.body[0].kind),
        }
    }

    // ── Literals ─────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_int_lit() {
        let e = first_expr("func f() -> int:\n    return 42\n");
        assert!(matches!(e.kind, ExprKind::IntLit(42)));
    }

    #[test]
    fn test_expr_int_lit_negative() {
        let e = first_expr("func f() -> int:\n    return -1\n");
        // could be IntLit(-1) or UnaryOp(Neg, IntLit(1))
        match &e.kind {
            ExprKind::IntLit(-1) => {}
            ExprKind::UnaryOp(UnaryOp::Neg, inner) => {
                assert!(matches!(inner.kind, ExprKind::IntLit(1)));
            }
            _ => panic!("unexpected expr: {:?}", e.kind),
        }
    }

    #[test]
    fn test_expr_float_lit() {
        let e = first_expr("func f() -> float:\n    return 3.14\n");
        assert!(matches!(e.kind, ExprKind::FloatLit(v) if (v - 3.14).abs() < 1e-9));
    }

    #[test]
    fn test_expr_string_lit() {
        let e = first_expr("func f() -> String:\n    return \"hello\"\n");
        assert!(matches!(e.kind, ExprKind::StringLit(ref s) if s == "hello"));
    }

    #[test]
    fn test_expr_bool_lit_true() {
        let e = first_expr("func f() -> bool:\n    return true\n");
        assert!(matches!(e.kind, ExprKind::BoolLit(true)));
    }

    #[test]
    fn test_expr_bool_lit_false() {
        let e = first_expr("func f() -> bool:\n    return false\n");
        assert!(matches!(e.kind, ExprKind::BoolLit(false)));
    }

    #[test]
    fn test_expr_null() {
        let e = first_expr("func f():\n    return null\n");
        assert!(matches!(e.kind, ExprKind::Null));
    }

    // ── Names ────────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_name() {
        let e = first_expr("func f(x: int) -> int:\n    return x\n");
        assert!(matches!(e.kind, ExprKind::Name(ref n) if n == "x"));
    }

    #[test]
    fn test_expr_self() {
        let e = first_expr("func f():\n    return self\n");
        assert!(matches!(e.kind, ExprKind::SelfExpr));
    }

    #[test]
    fn test_expr_super() {
        let e = first_expr("func f():\n    return super\n");
        assert!(matches!(e.kind, ExprKind::SuperExpr));
    }

    // ── Access ───────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_attribute_access() {
        let e = first_expr("func f() -> int:\n    return self.hp\n");
        match &e.kind {
            ExprKind::Attribute(obj, attr) => {
                assert!(matches!(obj.kind, ExprKind::SelfExpr));
                assert_eq!(attr.value, "hp");
            }
            _ => panic!("expected Attribute"),
        }
    }

    #[test]
    fn test_expr_subscript() {
        let e = first_expr("func f(arr: Array) -> int:\n    return arr[0]\n");
        match &e.kind {
            ExprKind::Subscript(obj, idx) => {
                assert!(matches!(obj.kind, ExprKind::Name(ref n) if n == "arr"));
                assert!(matches!(idx.kind, ExprKind::IntLit(0)));
            }
            _ => panic!("expected Subscript"),
        }
    }

    // ── Calls ────────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_call_no_args() {
        let e = first_expr("func f():\n    foo()\n");
        match &e.kind {
            ExprKind::Call { callee, args, kwargs } => {
                assert!(matches!(callee.kind, ExprKind::Name(ref n) if n == "foo"));
                assert!(args.is_empty());
                assert!(kwargs.is_empty());
            }
            _ => panic!("expected Call"),
        }
    }

    #[test]
    fn test_expr_call_with_args() {
        let e = first_expr("func f():\n    print(1, 2, 3)\n");
        match &e.kind {
            ExprKind::Call { args, .. } => assert_eq!(args.len(), 3),
            _ => panic!("expected Call"),
        }
    }

    #[test]
    fn test_expr_call_method() {
        let e = first_expr("func f():\n    self.take_damage(10)\n");
        match &e.kind {
            ExprKind::Call { callee, args, .. } => {
                assert!(matches!(callee.kind, ExprKind::Attribute(_, _)));
                assert_eq!(args.len(), 1);
            }
            _ => panic!("expected Call"),
        }
    }

    #[test]
    fn test_expr_call_with_kwargs() {
        // GDScript doesn't natively use kwargs in the same way, but the AST supports it
        // Test that a named argument parses into kwargs
        let e = first_expr("func f():\n    foo(key = 1)\n");
        match &e.kind {
            ExprKind::Call { kwargs, .. } => assert_eq!(kwargs.len(), 1),
            _ => panic!("expected Call"),
        }
    }

    // ── Binary operators ─────────────────────────────────────────────────────

    #[test]
    fn test_expr_binop_add() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a + b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Add, _)));
    }

    #[test]
    fn test_expr_binop_sub() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a - b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Sub, _)));
    }

    #[test]
    fn test_expr_binop_mul() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a * b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Mul, _)));
    }

    #[test]
    fn test_expr_binop_div() {
        let e = first_expr("func f(a: int, b: int) -> float:\n    return a / b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Div, _)));
    }

    #[test]
    fn test_expr_binop_mod() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a % b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Mod, _)));
    }

    #[test]
    fn test_expr_binop_pow() {
        let e = first_expr("func f(a: float, b: float) -> float:\n    return a ** b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Pow, _)));
    }

    #[test]
    fn test_expr_binop_eq() {
        let e = first_expr("func f(a: int, b: int) -> bool:\n    return a == b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Eq, _)));
    }

    #[test]
    fn test_expr_binop_ne() {
        let e = first_expr("func f(a: int, b: int) -> bool:\n    return a != b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Ne, _)));
    }

    #[test]
    fn test_expr_binop_lt() {
        let e = first_expr("func f(a: int, b: int) -> bool:\n    return a < b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Lt, _)));
    }

    #[test]
    fn test_expr_binop_gt() {
        let e = first_expr("func f(a: int, b: int) -> bool:\n    return a > b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Gt, _)));
    }

    #[test]
    fn test_expr_binop_le() {
        let e = first_expr("func f(a: int, b: int) -> bool:\n    return a <= b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Le, _)));
    }

    #[test]
    fn test_expr_binop_ge() {
        let e = first_expr("func f(a: int, b: int) -> bool:\n    return a >= b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Ge, _)));
    }

    #[test]
    fn test_expr_binop_and() {
        let e = first_expr("func f(a: bool, b: bool) -> bool:\n    return a and b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::And, _)));
    }

    #[test]
    fn test_expr_binop_or() {
        let e = first_expr("func f(a: bool, b: bool) -> bool:\n    return a or b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Or, _)));
    }

    #[test]
    fn test_expr_binop_bitand() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a & b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::BitAnd, _)));
    }

    #[test]
    fn test_expr_binop_bitor() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a | b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::BitOr, _)));
    }

    #[test]
    fn test_expr_binop_bitxor() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a ^ b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::BitXor, _)));
    }

    #[test]
    fn test_expr_binop_shl() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a << b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Shl, _)));
    }

    #[test]
    fn test_expr_binop_shr() {
        let e = first_expr("func f(a: int, b: int) -> int:\n    return a >> b\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Shr, _)));
    }

    #[test]
    fn test_expr_binop_is() {
        let e = first_expr("func f(n: Node) -> bool:\n    return n is Node2D\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::Is, _)));
    }

    #[test]
    fn test_expr_binop_is_not() {
        let e = first_expr("func f(n: Node) -> bool:\n    return n is not Node2D\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::IsNot, _)));
    }

    #[test]
    fn test_expr_binop_in() {
        let e = first_expr("func f(x: int, arr: Array) -> bool:\n    return x in arr\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::In, _)));
    }

    #[test]
    fn test_expr_binop_not_in() {
        let e = first_expr("func f(x: int, arr: Array) -> bool:\n    return x not in arr\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::NotIn, _)));
    }

    #[test]
    fn test_expr_binop_as() {
        let e = first_expr("func f(n: Node):\n    return n as Node2D\n");
        assert!(matches!(e.kind, ExprKind::BinOp(_, BinOp::As, _)));
    }

    // ── Unary operators ──────────────────────────────────────────────────────

    #[test]
    fn test_expr_unary_neg() {
        let e = first_expr("func f(x: int) -> int:\n    return -x\n");
        assert!(matches!(e.kind, ExprKind::UnaryOp(UnaryOp::Neg, _)));
    }

    #[test]
    fn test_expr_unary_not() {
        let e = first_expr("func f(x: bool) -> bool:\n    return not x\n");
        assert!(matches!(e.kind, ExprKind::UnaryOp(UnaryOp::Not, _)));
    }

    #[test]
    fn test_expr_unary_bitnot() {
        let e = first_expr("func f(x: int) -> int:\n    return ~x\n");
        assert!(matches!(e.kind, ExprKind::UnaryOp(UnaryOp::BitNot, _)));
    }

    // ── Await ────────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_await() {
        let f = first_func("func fetch():\n    var result := await get_tree().process_frame\n");
        let stmts = &f.body;
        match &stmts[0].kind {
            StmtKind::VarDecl(v) => {
                let init = v.initializer.as_ref().unwrap();
                assert!(matches!(init.kind, ExprKind::Await(_)));
            }
            _ => panic!("expected VarDecl"),
        }
    }

    #[test]
    fn test_expr_await_sets_is_coroutine() {
        let f = first_func("func fetch():\n    await some_signal\n");
        assert!(f.is_coroutine);
    }

    // ── Ternary ──────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_ternary() {
        let e = first_expr("func f(x: bool) -> int:\n    return 1 if x else 0\n");
        assert!(matches!(e.kind, ExprKind::Ternary { .. }));
    }

    #[test]
    fn test_expr_ternary_branches() {
        let e = first_expr("func f(x: bool) -> int:\n    return 10 if x else 20\n");
        match &e.kind {
            ExprKind::Ternary { then_expr, else_expr, .. } => {
                assert!(matches!(then_expr.kind, ExprKind::IntLit(10)));
                assert!(matches!(else_expr.kind, ExprKind::IntLit(20)));
            }
            _ => panic!("expected Ternary"),
        }
    }

    // ── Lambda ───────────────────────────────────────────────────────────────

    #[test]
    fn test_expr_lambda_no_params() {
        let e = first_expr("func f():\n    var fn := func(): 42\n");
        assert!(matches!(e.kind, ExprKind::Lambda { .. }));
    }

    #[test]
    fn test_expr_lambda_with_params() {
        let e = first_expr("func f():\n    var fn := func(x: int): x * 2\n");
        match &e.kind {
            ExprKind::Lambda { params, .. } => assert_eq!(params.len(), 1),
            _ => panic!("expected Lambda"),
        }
    }

    #[test]
    fn test_expr_lambda_is_coroutine_false_without_await() {
        let e = first_expr("func f():\n    var fn := func(): 42\n");
        match &e.kind {
            ExprKind::Lambda { is_coroutine, .. } => assert!(!is_coroutine),
            _ => panic!("expected Lambda"),
        }
    }

    #[test]
    fn test_expr_lambda_is_coroutine_true_with_await_in_body() {
        // await inside the lambda — lambda.is_coroutine must be true
        let e = first_expr(
            "func outer():\n    var fn := func():\n        await some_signal\n",
        );
        match &e.kind {
            ExprKind::Lambda { is_coroutine, .. } => {
                assert!(*is_coroutine, "lambda should be marked coroutine");
            }
            _ => panic!("expected Lambda"),
        }
    }

    #[test]
    fn test_expr_lambda_block_body_multi_stmt() {
        // func(x): \n    var y := x * 2\n    return y
        // body is Vec<Stmt> with 2 elements
        let e = first_expr(
            "func f():\n    var fn := func(x: int):\n        var y := x * 2\n        return y\n",
        );
        match &e.kind {
            ExprKind::Lambda { body, .. } => {
                assert_eq!(body.len(), 2, "lambda body should have 2 statements");
                assert!(matches!(body[0].kind, StmtKind::VarDecl(_)));
                assert!(matches!(body[1].kind, StmtKind::Return(_)));
            }
            _ => panic!("expected Lambda"),
        }
    }

    // ── Array and Dict literals ───────────────────────────────────────────────

    #[test]
    fn test_expr_array_literal_empty() {
        let e = first_expr("func f() -> Array:\n    return []\n");
        assert!(matches!(e.kind, ExprKind::Array(ref elems) if elems.is_empty()));
    }

    #[test]
    fn test_expr_array_literal_elements() {
        let e = first_expr("func f() -> Array:\n    return [1, 2, 3]\n");
        assert!(matches!(e.kind, ExprKind::Array(ref elems) if elems.len() == 3));
    }

    #[test]
    fn test_expr_dict_literal_empty() {
        let e = first_expr("func f() -> Dictionary:\n    return {}\n");
        assert!(matches!(e.kind, ExprKind::Dict(ref pairs) if pairs.is_empty()));
    }

    #[test]
    fn test_expr_dict_literal_pairs() {
        let e = first_expr("func f() -> Dictionary:\n    return {\"a\": 1, \"b\": 2}\n");
        assert!(matches!(e.kind, ExprKind::Dict(ref pairs) if pairs.len() == 2));
    }

    // ── Node shorthands ──────────────────────────────────────────────────────

    #[test]
    fn test_expr_get_node() {
        let e = first_expr("func f():\n    var n := $Player\n");
        assert!(matches!(e.kind, ExprKind::GetNode(ref s) if s.value == "Player"));
    }

    #[test]
    fn test_expr_get_node_path() {
        let e = first_expr("func f():\n    var n := $UI/HealthBar\n");
        assert!(matches!(e.kind, ExprKind::GetNode(ref s) if s.value == "UI/HealthBar"));
    }

    #[test]
    fn test_expr_unique_node() {
        let e = first_expr("func f():\n    var n := %HealthBar\n");
        assert!(matches!(e.kind, ExprKind::UniqueNode(ref s) if s.value == "HealthBar"));
    }

    // ── Inferred type is None after parsing ──────────────────────────────────

    #[test]
    fn test_expr_inferred_type_none_after_parse_int_lit() {
        let e = first_expr("func f() -> int:\n    return 1\n");
        assert!(e.inferred_type.is_none());
    }

    #[test]
    fn test_expr_inferred_type_none_after_parse_call() {
        let e = first_expr("func f():\n    foo()\n");
        assert!(e.inferred_type.is_none());
    }

    // ── Operator precedence ──────────────────────────────────────────────────

    #[test]
    fn test_precedence_mul_before_add() {
        // a + b * c  should parse as  a + (b * c)
        let e = first_expr("func f(a: int, b: int, c: int) -> int:\n    return a + b * c\n");
        match &e.kind {
            ExprKind::BinOp(_, BinOp::Add, rhs) => {
                assert!(matches!(rhs.kind, ExprKind::BinOp(_, BinOp::Mul, _)));
            }
            _ => panic!("expected Add at top level, got {:?}", e.kind),
        }
    }

    #[test]
    fn test_precedence_parens_override() {
        // (a + b) * c  should parse as  (a + b) * c
        let e = first_expr("func f(a: int, b: int, c: int) -> int:\n    return (a + b) * c\n");
        match &e.kind {
            ExprKind::BinOp(lhs, BinOp::Mul, _) => {
                assert!(matches!(lhs.kind, ExprKind::BinOp(_, BinOp::Add, _)));
            }
            _ => panic!("expected Mul at top level, got {:?}", e.kind),
        }
    }

    #[test]
    fn test_precedence_pow_is_left_associative() {
        // Per spec: ** is left-associative, so 2 ** 2 ** 3 == (2 ** 2) ** 3
        // The top-level node is Pow and its LHS is also Pow.
        let e = first_expr("func f() -> int:\n    return 2 ** 2 ** 3\n");
        match &e.kind {
            ExprKind::BinOp(lhs, BinOp::Pow, _) => {
                assert!(
                    matches!(lhs.kind, ExprKind::BinOp(_, BinOp::Pow, _)),
                    "LHS of ** should itself be **, got {:?}",
                    lhs.kind,
                );
            }
            _ => panic!("expected Pow at top level, got {:?}", e.kind),
        }
    }

    #[test]
    fn test_precedence_unary_neg_applied_after_pow() {
        // Per spec: ** has higher precedence than unary -/+/~
        // so -a ** 2 parses as -(a ** 2), not (-a) ** 2
        let e = first_expr("func f(a: float) -> float:\n    return -a ** 2\n");
        match &e.kind {
            ExprKind::UnaryOp(UnaryOp::Neg, inner) => {
                assert!(
                    matches!(inner.kind, ExprKind::BinOp(_, BinOp::Pow, _)),
                    "inner of unary neg should be Pow, got {:?}",
                    inner.kind,
                );
            }
            _ => panic!("expected UnaryOp(Neg) at top level, got {:?}", e.kind),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Spans
// ─────────────────────────────────────────────────────────────────────────────

mod span_tests {
    use super::*;

    #[test]
    fn test_item_span_has_test_file() {
        let file = parse_str("var x: int\n");
        assert_eq!(file.items[0].span().file, test_file());
    }

    #[test]
    fn test_func_span_has_test_file() {
        let f = first_func("func f():\n    pass\n");
        assert_eq!(f.span.file, test_file());
    }

    #[test]
    fn test_func_span_line_is_1_based() {
        let f = first_func("func f():\n    pass\n");
        assert!(f.span.line >= 1);
    }

    #[test]
    fn test_stmt_span_has_test_file() {
        let f = first_func("func f():\n    pass\n");
        assert_eq!(f.body[0].span.file, test_file());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Item accessor methods (as_func, as_class_var, etc.)
// ─────────────────────────────────────────────────────────────────────────────

mod item_accessor_tests {
    use super::*;

    #[test]
    fn test_as_func_returns_some_for_func() {
        let file = parse_str("func f():\n    pass\n");
        assert!(file.items[0].as_func().is_some());
    }

    #[test]
    fn test_as_func_returns_none_for_var() {
        let file = parse_str("var x: int\n");
        assert!(file.items[0].as_func().is_none());
    }

    #[test]
    fn test_as_class_var_returns_some_for_var() {
        let file = parse_str("var x: int\n");
        assert!(file.items[0].as_class_var().is_some());
    }

    #[test]
    fn test_as_class_var_returns_none_for_func() {
        let file = parse_str("func f():\n    pass\n");
        assert!(file.items[0].as_class_var().is_none());
    }

    #[test]
    fn test_as_signal_returns_some_for_signal() {
        let file = parse_str("signal fired\n");
        assert!(file.items[0].as_signal().is_some());
    }

    #[test]
    fn test_as_signal_returns_none_for_func() {
        let file = parse_str("func f():\n    pass\n");
        assert!(file.items[0].as_signal().is_none());
    }

    #[test]
    fn test_as_enum_returns_some_for_enum() {
        let file = parse_str("enum State { A, B }\n");
        assert!(file.items[0].as_enum().is_some());
    }

    #[test]
    fn test_as_enum_returns_none_for_var() {
        let file = parse_str("var x: int\n");
        assert!(file.items[0].as_enum().is_none());
    }

    #[test]
    fn test_as_const_returns_some_for_const() {
        let file = parse_str("const X = 1\n");
        assert!(file.items[0].as_const().is_some());
    }

    #[test]
    fn test_as_const_returns_none_for_var() {
        let file = parse_str("var x: int\n");
        assert!(file.items[0].as_const().is_none());
    }

    #[test]
    fn test_as_inner_class_returns_some_for_inner_class() {
        let file = parse_str("class Bullet:\n    pass\n");
        assert!(file.items[0].as_inner_class().is_some());
    }

    #[test]
    fn test_as_inner_class_returns_none_for_func() {
        let file = parse_str("func f():\n    pass\n");
        assert!(file.items[0].as_inner_class().is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Error recovery
// ─────────────────────────────────────────────────────────────────────────────

mod error_recovery_tests {
    use super::*;

    #[test]
    fn test_error_recovery_missing_colon_has_errors() {
        let (_, errs) = parse_recover("func f()\n    pass\n");
        assert!(!errs.is_empty());
    }

    #[test]
    fn test_error_recovery_missing_colon_still_produces_func() {
        let (file, _) = parse_recover("func f()\n    pass\n");
        assert_eq!(file.items.len(), 1);
        assert!(file.items[0].as_func().is_some());
    }

    #[test]
    fn test_error_recovery_multiple_items_partial_parse() {
        // First func is malformed; second func should still appear
        let (file, errs) = parse_recover(
            "func bad()\n    pass\nfunc good():\n    pass\n",
        );
        assert!(!errs.is_empty());
        // At least one item recovered
        assert!(!file.items.is_empty());
    }

    #[test]
    fn test_error_recovery_never_panics_on_garbage() {
        let (file, errs) = parse_recover("@@@@##!!\n");
        // Should not panic; errors expected
        let _ = (file, errs);
    }

    #[test]
    fn test_error_recovery_empty_func_body_error() {
        // A func with no body at all (no indent, no pass)
        let (_, errs) = parse_recover("func f():\n");
        assert!(!errs.is_empty());
    }

    #[test]
    fn test_error_recovery_unmatched_open_paren_has_errors() {
        let (_, errs) = parse_recover("func f():\n    var x = (1 + 2\n");
        assert!(!errs.is_empty());
    }

    #[test]
    fn test_error_recovery_unmatched_open_paren_returns_file_with_func() {
        let (file, _) = parse_recover("func f():\n    var x = (1 + 2\n");
        assert_eq!(file.items.len(), 1);
        assert!(file.items[0].as_func().is_some());
    }

    #[test]
    fn test_error_recovery_incomplete_if_has_errors() {
        // if with no condition — syntax error
        let (_, errs) = parse_recover("func f():\n    if\n");
        assert!(!errs.is_empty());
    }

    #[test]
    fn test_error_recovery_incomplete_while_has_errors() {
        // while with no condition — syntax error
        let (_, errs) = parse_recover("func f():\n    while\n");
        assert!(!errs.is_empty());
    }

    #[test]
    fn test_error_recovery_invalid_indentation_in_func_has_errors() {
        // Dedenting to an intermediate level that doesn't match any outer level
        let (_, errs) = parse_recover("func f():\n    pass\n  pass\n");
        assert!(!errs.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Full file — integration-style parse tests
// ─────────────────────────────────────────────────────────────────────────────

mod integration_tests {
    use super::*;

    #[test]
    fn test_parse_typical_player_script() {
        let source = "\
class_name Player
extends CharacterBody2D

const SPEED: float = 200.0

@export var health: int = 100

signal died

enum State { IDLE, RUN, JUMP }

var current_state: State = State.IDLE

func _ready():\n    pass\n\
func _physics_process(delta: float):\n    pass\n\
func take_damage(amount: int) -> void:\n    health -= amount\n    if health <= 0:\n        emit_signal(\"died\")\n";

        let file = parse_str(source);
        assert_eq!(file.class_name.as_ref().map(|s| s.value.as_str()), Some("Player"));
        assert_eq!(file.extends.as_ref().map(|s| s.value.as_str()), Some("CharacterBody2D"));
        // const, export var, signal, enum, var, _ready, _physics_process, take_damage
        assert!(file.items.len() >= 6);
    }

    #[test]
    fn test_parse_coroutine_function() {
        let source = "\
func async_load(path: String):\n    var res := await ResourceLoader.load_threaded_get(path)\n    return res\n";
        let f = first_func(source);
        assert!(f.is_coroutine);
        assert!(!f.is_virtual);
        assert!(f.virtual_trait.is_none());
        assert!(f.inferred_return_type.is_none());
    }

    #[test]
    fn test_parse_nested_control_flow() {
        let source = "\
func process(items: Array) -> int:\n\
    var total := 0\n\
    for item in items:\n\
        if item > 0:\n\
            total += item\n\
        else:\n\
            continue\n\
    return total\n";
        let f = first_func(source);
        assert_eq!(f.body.len(), 3); // var decl, for, return
    }

    #[test]
    fn test_parse_match_comprehensive() {
        let source = "\
func describe(state: int) -> String:\n\
    match state:\n\
        0:\n\
            return \"zero\"\n\
        1, 2:\n\
            return \"one or two\"\n\
        n when n < 0:\n\
            return \"negative\"\n\
        _:\n\
            return \"other\"\n";
        let f = first_func(source);
        match &f.body[0].kind {
            StmtKind::Match(m) => {
                assert_eq!(m.arms.len(), 4);
                assert!(matches!(m.arms[0].pattern, MatchPattern::Literal(_)));
                assert!(matches!(m.arms[1].pattern, MatchPattern::Alternative(_)));
                assert!(m.arms[2].guard.is_some());
                assert!(matches!(m.arms[3].pattern, MatchPattern::Wildcard));
            }
            _ => panic!("expected Match"),
        }
    }
}
