//! Exhaustive unit tests for the `ast` module.
//!
//! Tests are written against the specification in `docs/api/ast.md` and are
//! expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! Since `ast` is a pure data module (no parsing logic), tests construct
//! AST nodes directly and verify field values, accessor methods, and derive
//! traits. No source-text parsing is performed here.

use super::*;
use crate::shared::{Span, Spanned, InferredType};

// ─────────────────────────────────────────────────────────────────────────────
// Test helpers
// ─────────────────────────────────────────────────────────────────────────────

fn sp() -> Span {
    Span::dummy()
}

fn spd<T>(v: T) -> Spanned<T> {
    Spanned::dummy(v)
}

/// Minimal `IntLit` expression with a dummy span and no inferred type.
fn int_expr(n: i64) -> Expr {
    Expr { span: sp(), inferred_type: None, kind: ExprKind::IntLit(n) }
}

/// Minimal `BoolLit` expression.
fn bool_expr(b: bool) -> Expr {
    Expr { span: sp(), inferred_type: None, kind: ExprKind::BoolLit(b) }
}

/// Minimal `Name` expression.
fn name_expr(s: &str) -> Expr {
    Expr { span: sp(), inferred_type: None, kind: ExprKind::Name(s.to_string()) }
}

/// Minimal `Pass` statement.
fn pass_stmt() -> Stmt {
    Stmt { span: sp(), kind: StmtKind::Pass }
}

// ─────────────────────────────────────────────────────────────────────────────
// File
// ─────────────────────────────────────────────────────────────────────────────

mod file_tests {
    use super::*;

    #[test]
    fn test_file_empty_no_class_name_no_extends() {
        let f = File { span: sp(), class_name: None, extends: None, items: vec![] };
        assert!(f.class_name.is_none());
        assert!(f.extends.is_none());
        assert!(f.items.is_empty());
    }

    #[test]
    fn test_file_with_class_name() {
        let f = File {
            span: sp(),
            class_name: Some(spd("MyClass".to_string())),
            extends: None,
            items: vec![],
        };
        assert_eq!(f.class_name.as_ref().unwrap().value, "MyClass");
    }

    #[test]
    fn test_file_with_extends() {
        let f = File {
            span: sp(),
            class_name: None,
            extends: Some(spd("Node2D".to_string())),
            items: vec![],
        };
        assert_eq!(f.extends.as_ref().unwrap().value, "Node2D");
    }

    #[test]
    fn test_file_with_class_name_and_extends() {
        let f = File {
            span: sp(),
            class_name: Some(spd("Player".to_string())),
            extends: Some(spd("CharacterBody2D".to_string())),
            items: vec![],
        };
        assert_eq!(f.class_name.as_ref().unwrap().value, "Player");
        assert_eq!(f.extends.as_ref().unwrap().value, "CharacterBody2D");
    }

    #[test]
    fn test_file_items_populated() {
        let sig = Signal { span: sp(), name: spd("hit".to_string()), params: vec![] };
        let f = File {
            span: sp(),
            class_name: None,
            extends: None,
            items: vec![Item::Signal(sig)],
        };
        assert_eq!(f.items.len(), 1);
    }

    #[test]
    fn test_file_debug_clone_eq() {
        let f = File { span: sp(), class_name: None, extends: None, items: vec![] };
        let c = f.clone();
        assert_eq!(f, c);
        let _ = format!("{f:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Item — enum variants and accessor methods
// ─────────────────────────────────────────────────────────────────────────────

mod item_tests {
    use super::*;
    use std::path::PathBuf;

    fn make_func() -> Func {
        Func {
            span: sp(),
            name: spd("my_func".to_string()),
            params: vec![],
            return_type: None,
            body: vec![],
            is_static: false,
            is_coroutine: false,
            is_virtual: false,
            virtual_trait: None,
            inferred_return_type: None,
        }
    }

    fn make_class_var() -> ClassVar {
        ClassVar {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        }
    }

    fn make_signal() -> Signal {
        Signal { span: sp(), name: spd("fired".to_string()), params: vec![] }
    }

    fn make_enum() -> GdEnum {
        GdEnum { span: sp(), name: spd("State".to_string()), variants: vec![] }
    }

    fn make_const() -> Const {
        Const {
            span: sp(),
            name: spd("MAX_SPEED".to_string()),
            type_hint: None,
            value: int_expr(100),
            inferred_type: None,
        }
    }

    fn make_inner_class() -> InnerClass {
        InnerClass { span: sp(), name: spd("Inner".to_string()), extends: None, items: vec![] }
    }

    // as_func
    #[test]
    fn test_item_func_as_func_returns_some() {
        let item = Item::Func(make_func());
        assert!(item.as_func().is_some());
    }

    #[test]
    fn test_item_func_as_func_name_correct() {
        let item = Item::Func(make_func());
        assert_eq!(item.as_func().unwrap().name.value, "my_func");
    }

    #[test]
    fn test_item_non_func_as_func_returns_none() {
        assert!(Item::ClassVar(make_class_var()).as_func().is_none());
        assert!(Item::Signal(make_signal()).as_func().is_none());
        assert!(Item::Enum(make_enum()).as_func().is_none());
        assert!(Item::Const(make_const()).as_func().is_none());
        assert!(Item::InnerClass(make_inner_class()).as_func().is_none());
    }

    // as_class_var
    #[test]
    fn test_item_class_var_as_class_var_returns_some() {
        assert!(Item::ClassVar(make_class_var()).as_class_var().is_some());
    }

    #[test]
    fn test_item_non_class_var_as_class_var_returns_none() {
        assert!(Item::Func(make_func()).as_class_var().is_none());
        assert!(Item::Signal(make_signal()).as_class_var().is_none());
        assert!(Item::Enum(make_enum()).as_class_var().is_none());
        assert!(Item::Const(make_const()).as_class_var().is_none());
        assert!(Item::InnerClass(make_inner_class()).as_class_var().is_none());
    }

    // as_signal
    #[test]
    fn test_item_signal_as_signal_returns_some() {
        assert!(Item::Signal(make_signal()).as_signal().is_some());
    }

    #[test]
    fn test_item_non_signal_as_signal_returns_none() {
        assert!(Item::Func(make_func()).as_signal().is_none());
        assert!(Item::ClassVar(make_class_var()).as_signal().is_none());
        assert!(Item::Enum(make_enum()).as_signal().is_none());
        assert!(Item::Const(make_const()).as_signal().is_none());
        assert!(Item::InnerClass(make_inner_class()).as_signal().is_none());
    }

    // as_enum
    #[test]
    fn test_item_enum_as_enum_returns_some() {
        assert!(Item::Enum(make_enum()).as_enum().is_some());
    }

    #[test]
    fn test_item_non_enum_as_enum_returns_none() {
        assert!(Item::Func(make_func()).as_enum().is_none());
        assert!(Item::ClassVar(make_class_var()).as_enum().is_none());
        assert!(Item::Const(make_const()).as_enum().is_none());
        assert!(Item::Signal(make_signal()).as_enum().is_none());
        assert!(Item::InnerClass(make_inner_class()).as_enum().is_none());
    }

    // as_const
    #[test]
    fn test_item_const_as_const_returns_some() {
        assert!(Item::Const(make_const()).as_const().is_some());
    }

    #[test]
    fn test_item_non_const_as_const_returns_none() {
        assert!(Item::Func(make_func()).as_const().is_none());
        assert!(Item::Signal(make_signal()).as_const().is_none());
        assert!(Item::InnerClass(make_inner_class()).as_const().is_none());
        assert!(Item::ClassVar(make_class_var()).as_const().is_none());
        assert!(Item::Enum(make_enum()).as_const().is_none());
    }

    // as_inner_class
    #[test]
    fn test_item_inner_class_as_inner_class_returns_some() {
        assert!(Item::InnerClass(make_inner_class()).as_inner_class().is_some());
    }

    #[test]
    fn test_item_non_inner_class_as_inner_class_returns_none() {
        assert!(Item::Func(make_func()).as_inner_class().is_none());
        assert!(Item::ClassVar(make_class_var()).as_inner_class().is_none());
        assert!(Item::Enum(make_enum()).as_inner_class().is_none());
        assert!(Item::Signal(make_signal()).as_inner_class().is_none());
        assert!(Item::Const(make_const()).as_inner_class().is_none());
    }

    // span()
    #[test]
    fn test_item_func_span_delegates_to_inner() {
        let mut f = make_func();
        f.span = Span::new(PathBuf::from("t.gd"), 5, 1, 4);
        assert_eq!(Item::Func(f).span().line, 5);
    }

    #[test]
    fn test_item_class_var_span_delegates_to_inner() {
        let mut cv = make_class_var();
        cv.span = Span::new(PathBuf::from("t.gd"), 10, 3, 6);
        assert_eq!(Item::ClassVar(cv).span().line, 10);
    }

    #[test]
    fn test_item_signal_span_delegates_to_inner() {
        let mut s = make_signal();
        s.span = Span::new(PathBuf::from("t.gd"), 2, 1, 6);
        assert_eq!(Item::Signal(s).span().line, 2);
    }

    #[test]
    fn test_item_enum_span_delegates_to_inner() {
        let mut e = make_enum();
        e.span = Span::new(PathBuf::from("t.gd"), 7, 1, 4);
        assert_eq!(Item::Enum(e).span().line, 7);
    }

    #[test]
    fn test_item_const_span_delegates_to_inner() {
        let mut c = make_const();
        c.span = Span::new(PathBuf::from("t.gd"), 3, 1, 5);
        assert_eq!(Item::Const(c).span().line, 3);
    }

    #[test]
    fn test_item_inner_class_span_delegates_to_inner() {
        let mut ic = make_inner_class();
        ic.span = Span::new(PathBuf::from("t.gd"), 15, 1, 5);
        assert_eq!(Item::InnerClass(ic).span().line, 15);
    }

    // derive traits
    #[test]
    fn test_item_debug_clone_eq() {
        let item = Item::Func(make_func());
        let c = item.clone();
        assert_eq!(item, c);
        let _ = format!("{item:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassVar
// ─────────────────────────────────────────────────────────────────────────────

mod class_var_tests {
    use super::*;

    #[test]
    fn test_class_var_minimal_fields_all_none() {
        let cv = ClassVar {
            span: sp(),
            name: spd("health".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        };
        assert!(cv.type_hint.is_none());
        assert!(cv.default_value.is_none());
        assert!(cv.annotations.is_empty());
        assert!(cv.inferred_type.is_none());
    }

    #[test]
    fn test_class_var_name_stored() {
        let cv = ClassVar {
            span: sp(),
            name: spd("speed".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        };
        assert_eq!(cv.name.value, "speed");
    }

    #[test]
    fn test_class_var_with_type_hint() {
        let cv = ClassVar {
            span: sp(),
            name: spd("speed".to_string()),
            type_hint: Some(TypeExpr::Named(spd("float".to_string()))),
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        };
        assert!(cv.type_hint.is_some());
        assert_eq!(cv.type_hint.as_ref().unwrap().name(), "float");
    }

    #[test]
    fn test_class_var_with_default_value() {
        let cv = ClassVar {
            span: sp(),
            name: spd("score".to_string()),
            type_hint: None,
            default_value: Some(int_expr(0)),
            annotations: vec![],
            inferred_type: None,
        };
        assert!(cv.default_value.is_some());
    }

    #[test]
    fn test_class_var_with_annotations() {
        let cv = ClassVar {
            span: sp(),
            name: spd("value".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![Annotation::Export, Annotation::OnReady],
            inferred_type: None,
        };
        assert_eq!(cv.annotations.len(), 2);
    }

    #[test]
    fn test_class_var_inferred_type_none_initially() {
        let cv = ClassVar {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        };
        assert!(cv.inferred_type.is_none());
    }

    #[test]
    fn test_class_var_inferred_type_can_be_set() {
        let mut cv = ClassVar {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        };
        cv.inferred_type = Some(InferredType::Int);
        assert_eq!(cv.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_class_var_debug_clone_eq() {
        let cv = ClassVar {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            annotations: vec![],
            inferred_type: None,
        };
        let c = cv.clone();
        assert_eq!(cv, c);
        let _ = format!("{cv:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Func
// ─────────────────────────────────────────────────────────────────────────────

mod func_tests {
    use super::*;

    fn minimal_func(name: &str) -> Func {
        Func {
            span: sp(),
            name: spd(name.to_string()),
            params: vec![],
            return_type: None,
            body: vec![],
            is_static: false,
            is_coroutine: false,
            is_virtual: false,
            virtual_trait: None,
            inferred_return_type: None,
        }
    }

    #[test]
    fn test_func_defaults_are_false_and_none() {
        let f = minimal_func("update");
        assert!(!f.is_static);
        assert!(!f.is_coroutine);
        assert!(!f.is_virtual);
        assert!(f.virtual_trait.is_none());
        assert!(f.inferred_return_type.is_none());
        assert!(f.return_type.is_none());
        assert!(f.params.is_empty());
        assert!(f.body.is_empty());
    }

    #[test]
    fn test_func_is_static_flag() {
        let mut f = minimal_func("create");
        f.is_static = true;
        assert!(f.is_static);
    }

    #[test]
    fn test_func_is_coroutine_flag() {
        let mut f = minimal_func("load_data");
        f.is_coroutine = true;
        assert!(f.is_coroutine);
    }

    #[test]
    fn test_func_is_virtual_with_trait_name() {
        let mut f = minimal_func("_ready");
        f.is_virtual = true;
        f.virtual_trait = Some("INode".to_string());
        assert!(f.is_virtual);
        assert_eq!(f.virtual_trait.as_deref(), Some("INode"));
    }

    #[test]
    fn test_func_inferred_return_type_settable() {
        let mut f = minimal_func("get_hp");
        f.inferred_return_type = Some(InferredType::Int);
        assert_eq!(f.inferred_return_type, Some(InferredType::Int));
    }

    #[test]
    fn test_func_with_return_type_expr() {
        let mut f = minimal_func("get_name");
        f.return_type = Some(TypeExpr::Named(spd("String".to_string())));
        assert_eq!(f.return_type.as_ref().unwrap().name(), "String");
    }

    #[test]
    fn test_func_with_params() {
        let param = Param {
            span: sp(),
            name: spd("amount".to_string()),
            type_hint: Some(TypeExpr::Named(spd("int".to_string()))),
            default_value: None,
            inferred_type: None,
        };
        let mut f = minimal_func("take_damage");
        f.params = vec![param];
        assert_eq!(f.params.len(), 1);
        assert_eq!(f.params[0].name.value, "amount");
    }

    #[test]
    fn test_func_with_body() {
        let mut f = minimal_func("do_thing");
        f.body = vec![pass_stmt()];
        assert_eq!(f.body.len(), 1);
    }

    #[test]
    fn test_func_debug_clone_eq() {
        let f = minimal_func("foo");
        let c = f.clone();
        assert_eq!(f, c);
        let _ = format!("{f:?}");
    }

    // TEST-7: coherent Func where body contains Await and is_coroutine is true
    #[test]
    fn test_func_body_with_await_marks_coroutine_scenario() {
        let await_expr = Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::Await(Box::new(name_expr("signal_timeout"))),
        };
        let await_stmt = Stmt { span: sp(), kind: StmtKind::ExprStmt(await_expr) };
        let mut f = minimal_func("load_data");
        f.body = vec![await_stmt];
        f.is_coroutine = true;

        assert!(f.is_coroutine);
        assert_eq!(f.body.len(), 1);
        assert!(matches!(f.body[0].kind, StmtKind::ExprStmt(_)));
        if let StmtKind::ExprStmt(ref e) = f.body[0].kind {
            assert!(matches!(e.kind, ExprKind::Await(_)));
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Param
// ─────────────────────────────────────────────────────────────────────────────

mod param_tests {
    use super::*;

    #[test]
    fn test_param_minimal_all_none() {
        let p = Param {
            span: sp(),
            name: spd("delta".to_string()),
            type_hint: None,
            default_value: None,
            inferred_type: None,
        };
        assert_eq!(p.name.value, "delta");
        assert!(p.type_hint.is_none());
        assert!(p.default_value.is_none());
        assert!(p.inferred_type.is_none());
    }

    #[test]
    fn test_param_with_type_hint() {
        let p = Param {
            span: sp(),
            name: spd("speed".to_string()),
            type_hint: Some(TypeExpr::Named(spd("float".to_string()))),
            default_value: None,
            inferred_type: None,
        };
        assert_eq!(p.type_hint.as_ref().unwrap().name(), "float");
    }

    #[test]
    fn test_param_with_default_value() {
        let p = Param {
            span: sp(),
            name: spd("count".to_string()),
            type_hint: None,
            default_value: Some(int_expr(1)),
            inferred_type: None,
        };
        assert!(p.default_value.is_some());
    }

    #[test]
    fn test_param_inferred_type_settable() {
        let mut p = Param {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            inferred_type: None,
        };
        p.inferred_type = Some(InferredType::Float);
        assert_eq!(p.inferred_type, Some(InferredType::Float));
    }

    #[test]
    fn test_param_debug_clone_eq() {
        let p = Param {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            inferred_type: None,
        };
        let c = p.clone();
        assert_eq!(p, c);
        let _ = format!("{p:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Signal
// ─────────────────────────────────────────────────────────────────────────────

mod signal_tests {
    use super::*;

    #[test]
    fn test_signal_no_params() {
        let s = Signal { span: sp(), name: spd("health_depleted".to_string()), params: vec![] };
        assert_eq!(s.name.value, "health_depleted");
        assert!(s.params.is_empty());
    }

    #[test]
    fn test_signal_with_params() {
        let p = Param {
            span: sp(),
            name: spd("amount".to_string()),
            type_hint: None,
            default_value: None,
            inferred_type: None,
        };
        let s = Signal { span: sp(), name: spd("damaged".to_string()), params: vec![p] };
        assert_eq!(s.params.len(), 1);
        assert_eq!(s.params[0].name.value, "amount");
    }

    #[test]
    fn test_signal_multiple_params() {
        let make_param = |n: &str| Param {
            span: sp(),
            name: spd(n.to_string()),
            type_hint: None,
            default_value: None,
            inferred_type: None,
        };
        let s = Signal {
            span: sp(),
            name: spd("moved".to_string()),
            params: vec![make_param("old_pos"), make_param("new_pos")],
        };
        assert_eq!(s.params.len(), 2);
    }

    #[test]
    fn test_signal_debug_clone_eq() {
        let s = Signal { span: sp(), name: spd("fired".to_string()), params: vec![] };
        let c = s.clone();
        assert_eq!(s, c);
        let _ = format!("{s:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// GdEnum / EnumVariant
// ─────────────────────────────────────────────────────────────────────────────

mod enum_tests {
    use super::*;

    #[test]
    fn test_enum_empty_variants() {
        let e = GdEnum { span: sp(), name: spd("State".to_string()), variants: vec![] };
        assert_eq!(e.name.value, "State");
        assert!(e.variants.is_empty());
    }

    #[test]
    fn test_enum_variant_no_explicit_value() {
        let v = EnumVariant { span: sp(), name: spd("IDLE".to_string()), explicit_value: None };
        assert!(v.explicit_value.is_none());
    }

    #[test]
    fn test_enum_variant_with_explicit_value() {
        let v = EnumVariant { span: sp(), name: spd("RUNNING".to_string()), explicit_value: Some(5) };
        assert_eq!(v.explicit_value, Some(5));
    }

    #[test]
    fn test_enum_variant_negative_value() {
        let v = EnumVariant { span: sp(), name: spd("INVALID".to_string()), explicit_value: Some(-1) };
        assert_eq!(v.explicit_value, Some(-1));
    }

    #[test]
    fn test_enum_variant_zero_value() {
        let v = EnumVariant { span: sp(), name: spd("NONE".to_string()), explicit_value: Some(0) };
        assert_eq!(v.explicit_value, Some(0));
    }

    #[test]
    fn test_enum_with_mixed_variants() {
        let e = GdEnum {
            span: sp(),
            name: spd("Direction".to_string()),
            variants: vec![
                EnumVariant { span: sp(), name: spd("NONE".to_string()), explicit_value: Some(0) },
                EnumVariant { span: sp(), name: spd("UP".to_string()), explicit_value: None },
                EnumVariant { span: sp(), name: spd("DOWN".to_string()), explicit_value: None },
                EnumVariant { span: sp(), name: spd("LEFT".to_string()), explicit_value: Some(10) },
            ],
        };
        assert_eq!(e.variants.len(), 4);
        assert_eq!(e.variants[0].explicit_value, Some(0));
        assert!(e.variants[1].explicit_value.is_none());
        assert_eq!(e.variants[3].explicit_value, Some(10));
    }

    #[test]
    fn test_enum_debug_clone_eq() {
        let e = GdEnum {
            span: sp(),
            name: spd("Mode".to_string()),
            variants: vec![
                EnumVariant { span: sp(), name: spd("A".to_string()), explicit_value: None },
            ],
        };
        let c = e.clone();
        assert_eq!(e, c);
        let _ = format!("{e:?}");
    }

    #[test]
    fn test_enum_variant_debug_clone_eq() {
        let v = EnumVariant { span: sp(), name: spd("X".to_string()), explicit_value: Some(42) };
        let c = v.clone();
        assert_eq!(v, c);
        let _ = format!("{v:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Const
// ─────────────────────────────────────────────────────────────────────────────

mod const_tests {
    use super::*;

    #[test]
    fn test_const_no_type_hint() {
        let c = Const {
            span: sp(),
            name: spd("MAX_HP".to_string()),
            type_hint: None,
            value: int_expr(100),
            inferred_type: None,
        };
        assert_eq!(c.name.value, "MAX_HP");
        assert!(c.type_hint.is_none());
        assert!(c.inferred_type.is_none());
    }

    #[test]
    fn test_const_with_type_hint() {
        let c = Const {
            span: sp(),
            name: spd("PI".to_string()),
            type_hint: Some(TypeExpr::Named(spd("float".to_string()))),
            value: Expr { span: sp(), inferred_type: None, kind: ExprKind::FloatLit(3.14159) },
            inferred_type: None,
        };
        assert_eq!(c.type_hint.as_ref().unwrap().name(), "float");
    }

    #[test]
    fn test_const_string_value() {
        let c = Const {
            span: sp(),
            name: spd("GAME_NAME".to_string()),
            type_hint: None,
            value: Expr {
                span: sp(),
                inferred_type: None,
                kind: ExprKind::StringLit("My Game".to_string()),
            },
            inferred_type: None,
        };
        assert!(matches!(c.value.kind, ExprKind::StringLit(_)));
    }

    #[test]
    fn test_const_inferred_type_settable() {
        let mut c = Const {
            span: sp(),
            name: spd("SPEED".to_string()),
            type_hint: None,
            value: int_expr(200),
            inferred_type: None,
        };
        c.inferred_type = Some(InferredType::Int);
        assert_eq!(c.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_const_debug_clone_eq() {
        let c = Const {
            span: sp(),
            name: spd("X".to_string()),
            type_hint: None,
            value: int_expr(1),
            inferred_type: None,
        };
        let cl = c.clone();
        assert_eq!(c, cl);
        let _ = format!("{c:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// InnerClass
// ─────────────────────────────────────────────────────────────────────────────

mod inner_class_tests {
    use super::*;

    #[test]
    fn test_inner_class_minimal() {
        let ic = InnerClass {
            span: sp(),
            name: spd("Bullet".to_string()),
            extends: None,
            items: vec![],
        };
        assert_eq!(ic.name.value, "Bullet");
        assert!(ic.extends.is_none());
        assert!(ic.items.is_empty());
    }

    #[test]
    fn test_inner_class_with_extends() {
        let ic = InnerClass {
            span: sp(),
            name: spd("Player".to_string()),
            extends: Some(spd("Node2D".to_string())),
            items: vec![],
        };
        assert_eq!(ic.extends.as_ref().unwrap().value, "Node2D");
    }

    #[test]
    fn test_inner_class_with_items() {
        let sig = Signal { span: sp(), name: spd("hit".to_string()), params: vec![] };
        let ic = InnerClass {
            span: sp(),
            name: spd("Enemy".to_string()),
            extends: None,
            items: vec![Item::Signal(sig)],
        };
        assert_eq!(ic.items.len(), 1);
    }

    #[test]
    fn test_inner_class_nested_in_file() {
        let ic = InnerClass {
            span: sp(),
            name: spd("Sub".to_string()),
            extends: None,
            items: vec![],
        };
        let f = File {
            span: sp(),
            class_name: None,
            extends: None,
            items: vec![Item::InnerClass(ic)],
        };
        assert!(f.items[0].as_inner_class().is_some());
    }

    #[test]
    fn test_inner_class_debug_clone_eq() {
        let ic = InnerClass {
            span: sp(),
            name: spd("X".to_string()),
            extends: None,
            items: vec![],
        };
        let c = ic.clone();
        assert_eq!(ic, c);
        let _ = format!("{ic:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeExpr
// ─────────────────────────────────────────────────────────────────────────────

mod type_expr_tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_named_span_returns_inner_span() {
        let s = Span::new(PathBuf::from("t.gd"), 4, 2, 3);
        let te = TypeExpr::Named(Spanned::new("int".to_string(), s.clone()));
        assert_eq!(te.span(), &s);
    }

    #[test]
    fn test_named_name_returns_str() {
        let te = TypeExpr::Named(spd("Node2D".to_string()));
        assert_eq!(te.name(), "Node2D");
    }

    #[test]
    fn test_parameterized_span_returns_outer_span() {
        let s = Span::new(PathBuf::from("t.gd"), 7, 1, 10);
        let inner = TypeExpr::Named(spd("int".to_string()));
        let te = TypeExpr::Parameterized(Spanned::new("Array".to_string(), s.clone()), vec![inner]);
        assert_eq!(te.span(), &s);
    }

    #[test]
    fn test_parameterized_name_returns_outer_name() {
        let inner = TypeExpr::Named(spd("String".to_string()));
        let te = TypeExpr::Parameterized(spd("Array".to_string()), vec![inner]);
        assert_eq!(te.name(), "Array");
    }

    #[test]
    fn test_parameterized_empty_params() {
        let te = TypeExpr::Parameterized(spd("Dictionary".to_string()), vec![]);
        assert_eq!(te.name(), "Dictionary");
        if let TypeExpr::Parameterized(_, params) = &te {
            assert!(params.is_empty());
        }
    }

    #[test]
    fn test_parameterized_two_type_params() {
        let k = TypeExpr::Named(spd("String".to_string()));
        let v = TypeExpr::Named(spd("int".to_string()));
        let te = TypeExpr::Parameterized(spd("Dictionary".to_string()), vec![k, v]);
        if let TypeExpr::Parameterized(_, params) = &te {
            assert_eq!(params.len(), 2);
            assert_eq!(params[0].name(), "String");
            assert_eq!(params[1].name(), "int");
        } else {
            panic!("expected Parameterized");
        }
    }

    #[test]
    fn test_nested_parameterized() {
        // Array[Array[int]]
        let inner_int = TypeExpr::Named(spd("int".to_string()));
        let inner_array = TypeExpr::Parameterized(spd("Array".to_string()), vec![inner_int]);
        let outer = TypeExpr::Parameterized(spd("Array".to_string()), vec![inner_array]);
        assert_eq!(outer.name(), "Array");
        if let TypeExpr::Parameterized(_, params) = &outer {
            assert_eq!(params[0].name(), "Array");
        }
    }

    #[test]
    fn test_type_expr_debug_clone_eq() {
        let te = TypeExpr::Named(spd("int".to_string()));
        let c = te.clone();
        assert_eq!(te, c);
        let _ = format!("{te:?}");
    }

    #[test]
    fn test_type_expr_named_ne_parameterized() {
        let named = TypeExpr::Named(spd("Array".to_string()));
        let param = TypeExpr::Parameterized(spd("Array".to_string()), vec![]);
        assert_ne!(named, param);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Annotation
// ─────────────────────────────────────────────────────────────────────────────

mod annotation_tests {
    use super::*;

    #[test]
    fn test_annotation_export() {
        let a = Annotation::Export;
        assert_eq!(a, Annotation::Export);
        let _ = format!("{a:?}");
    }

    #[test]
    fn test_annotation_export_range_with_step() {
        let a = Annotation::ExportRange { min: 0.0, max: 100.0, step: Some(1.0) };
        if let Annotation::ExportRange { min, max, step } = a {
            assert_eq!(min, 0.0);
            assert_eq!(max, 100.0);
            assert_eq!(step, Some(1.0));
        } else {
            panic!("expected ExportRange");
        }
    }

    #[test]
    fn test_annotation_export_range_without_step() {
        let a = Annotation::ExportRange { min: -10.0, max: 10.0, step: None };
        if let Annotation::ExportRange { step, .. } = a {
            assert!(step.is_none());
        }
    }

    #[test]
    fn test_annotation_export_range_negative_min() {
        let a = Annotation::ExportRange { min: -100.0, max: 0.0, step: Some(0.5) };
        if let Annotation::ExportRange { min, step, .. } = a {
            assert_eq!(min, -100.0);
            assert_eq!(step, Some(0.5));
        }
    }

    #[test]
    fn test_annotation_export_enum_variants() {
        let a = Annotation::ExportEnum {
            variants: vec!["IDLE".to_string(), "RUN".to_string(), "JUMP".to_string()],
        };
        if let Annotation::ExportEnum { variants } = &a {
            assert_eq!(variants.len(), 3);
            assert_eq!(variants[0], "IDLE");
            assert_eq!(variants[2], "JUMP");
        }
    }

    #[test]
    fn test_annotation_export_enum_empty() {
        let a = Annotation::ExportEnum { variants: vec![] };
        if let Annotation::ExportEnum { variants } = &a {
            assert!(variants.is_empty());
        }
    }

    #[test]
    fn test_annotation_tool() {
        let a = Annotation::Tool;
        assert_eq!(a, Annotation::Tool);
    }

    #[test]
    fn test_annotation_on_ready() {
        let a = Annotation::OnReady;
        assert_eq!(a, Annotation::OnReady);
    }

    #[test]
    fn test_annotation_warning_ignore() {
        let a = Annotation::WarningIgnore("return_value_discarded".to_string());
        if let Annotation::WarningIgnore(msg) = &a {
            assert_eq!(msg, "return_value_discarded");
        }
    }

    #[test]
    fn test_annotation_unknown_no_args() {
        let a = Annotation::Unknown { name: "experimental".to_string(), args: vec![] };
        if let Annotation::Unknown { name, args } = &a {
            assert_eq!(name, "experimental");
            assert!(args.is_empty());
        }
    }

    #[test]
    fn test_annotation_unknown_with_args() {
        let a = Annotation::Unknown {
            name: "custom_hint".to_string(),
            args: vec!["arg1".to_string(), "arg2".to_string()],
        };
        if let Annotation::Unknown { args, .. } = &a {
            assert_eq!(args.len(), 2);
            assert_eq!(args[0], "arg1");
        }
    }

    #[test]
    fn test_annotation_debug_clone_eq() {
        let a = Annotation::Export;
        let c = a.clone();
        assert_eq!(a, c);
        let _ = format!("{a:?}");
    }

    #[test]
    fn test_annotation_export_range_debug_clone_eq() {
        let a = Annotation::ExportRange { min: 0.0, max: 1.0, step: None };
        let c = a.clone();
        assert_eq!(a, c);
        let _ = format!("{a:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Stmt / StmtKind — all variants constructible
// ─────────────────────────────────────────────────────────────────────────────

mod stmt_tests {
    use super::*;

    #[test]
    fn test_stmt_pass() {
        let s = Stmt { span: sp(), kind: StmtKind::Pass };
        assert!(matches!(s.kind, StmtKind::Pass));
    }

    #[test]
    fn test_stmt_break() {
        let s = Stmt { span: sp(), kind: StmtKind::Break };
        assert!(matches!(s.kind, StmtKind::Break));
    }

    #[test]
    fn test_stmt_continue() {
        let s = Stmt { span: sp(), kind: StmtKind::Continue };
        assert!(matches!(s.kind, StmtKind::Continue));
    }

    #[test]
    fn test_stmt_return_none() {
        let s = Stmt { span: sp(), kind: StmtKind::Return(None) };
        if let StmtKind::Return(e) = &s.kind {
            assert!(e.is_none());
        }
    }

    #[test]
    fn test_stmt_return_some() {
        let s = Stmt { span: sp(), kind: StmtKind::Return(Some(int_expr(42))) };
        if let StmtKind::Return(Some(e)) = &s.kind {
            assert!(matches!(e.kind, ExprKind::IntLit(42)));
        } else {
            panic!("expected Return(Some)");
        }
    }

    #[test]
    fn test_stmt_expr_stmt() {
        let call = Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::Call {
                callee: Box::new(name_expr("print")),
                args: vec![
                    Expr { span: sp(), inferred_type: None, kind: ExprKind::StringLit("hi".to_string()) },
                ],
                kwargs: vec![],
            },
        };
        let s = Stmt { span: sp(), kind: StmtKind::ExprStmt(call) };
        assert!(matches!(s.kind, StmtKind::ExprStmt(_)));
    }

    #[test]
    fn test_stmt_assign() {
        let s = Stmt {
            span: sp(),
            kind: StmtKind::Assign(AssignStmt { target: name_expr("x"), value: int_expr(5) }),
        };
        assert!(matches!(s.kind, StmtKind::Assign(_)));
    }

    #[test]
    fn test_stmt_aug_assign() {
        let s = Stmt {
            span: sp(),
            kind: StmtKind::AugAssign(AugAssignStmt {
                target: name_expr("score"),
                op: AugAssignOp::Add,
                value: int_expr(1),
            }),
        };
        assert!(matches!(s.kind, StmtKind::AugAssign(_)));
    }

    #[test]
    fn test_stmt_var_decl() {
        let s = Stmt {
            span: sp(),
            kind: StmtKind::VarDecl(VarDecl {
                name: spd("count".to_string()),
                type_hint: None,
                initializer: Some(int_expr(0)),
                is_inferred: false,
                inferred_type: None,
            }),
        };
        assert!(matches!(s.kind, StmtKind::VarDecl(_)));
    }

    #[test]
    fn test_stmt_if_variant() {
        let if_stmt = IfStmt {
            condition: bool_expr(true),
            then_body: vec![],
            elif_branches: vec![],
            else_body: None,
        };
        let s = Stmt { span: sp(), kind: StmtKind::If(if_stmt) };
        assert!(matches!(s.kind, StmtKind::If(_)));
    }

    #[test]
    fn test_stmt_for_variant() {
        let for_stmt = ForStmt {
            variable: spd("i".to_string()),
            type_hint: None,
            iterable: name_expr("items"),
            body: vec![],
        };
        let s = Stmt { span: sp(), kind: StmtKind::For(for_stmt) };
        assert!(matches!(s.kind, StmtKind::For(_)));
    }

    #[test]
    fn test_stmt_while_variant() {
        let while_stmt = WhileStmt { condition: bool_expr(true), body: vec![] };
        let s = Stmt { span: sp(), kind: StmtKind::While(while_stmt) };
        assert!(matches!(s.kind, StmtKind::While(_)));
    }

    #[test]
    fn test_stmt_match_variant() {
        let match_stmt = MatchStmt { value: name_expr("x"), arms: vec![] };
        let s = Stmt { span: sp(), kind: StmtKind::Match(match_stmt) };
        assert!(matches!(s.kind, StmtKind::Match(_)));
    }

    #[test]
    fn test_stmt_debug_clone_eq() {
        let s = pass_stmt();
        let c = s.clone();
        assert_eq!(s, c);
        let _ = format!("{s:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// IfStmt / ElifBranch
// ─────────────────────────────────────────────────────────────────────────────

mod if_stmt_tests {
    use super::*;

    #[test]
    fn test_if_stmt_minimal_no_elif_no_else() {
        let stmt = IfStmt {
            condition: bool_expr(true),
            then_body: vec![pass_stmt()],
            elif_branches: vec![],
            else_body: None,
        };
        assert!(stmt.elif_branches.is_empty());
        assert!(stmt.else_body.is_none());
    }

    #[test]
    fn test_if_stmt_with_else() {
        let stmt = IfStmt {
            condition: bool_expr(true),
            then_body: vec![pass_stmt()],
            elif_branches: vec![],
            else_body: Some(vec![pass_stmt()]),
        };
        assert!(stmt.else_body.is_some());
        assert_eq!(stmt.else_body.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_if_stmt_with_elif_branch() {
        let elif = ElifBranch { span: sp(), condition: bool_expr(false), body: vec![pass_stmt()] };
        let stmt = IfStmt {
            condition: bool_expr(true),
            then_body: vec![pass_stmt()],
            elif_branches: vec![elif],
            else_body: None,
        };
        assert_eq!(stmt.elif_branches.len(), 1);
    }

    #[test]
    fn test_if_stmt_multiple_elif_and_else() {
        let elif1 = ElifBranch { span: sp(), condition: name_expr("a"), body: vec![pass_stmt()] };
        let elif2 = ElifBranch { span: sp(), condition: name_expr("b"), body: vec![pass_stmt()] };
        let stmt = IfStmt {
            condition: name_expr("c"),
            then_body: vec![pass_stmt()],
            elif_branches: vec![elif1, elif2],
            else_body: Some(vec![pass_stmt()]),
        };
        assert_eq!(stmt.elif_branches.len(), 2);
        assert!(stmt.else_body.is_some());
    }

    #[test]
    fn test_elif_branch_stores_condition() {
        let elif = ElifBranch {
            span: sp(),
            condition: name_expr("flag"),
            body: vec![pass_stmt()],
        };
        assert!(matches!(elif.condition.kind, ExprKind::Name(_)));
    }

    #[test]
    fn test_if_stmt_debug_clone_eq() {
        let stmt = IfStmt {
            condition: bool_expr(true),
            then_body: vec![],
            elif_branches: vec![],
            else_body: None,
        };
        let c = stmt.clone();
        assert_eq!(stmt, c);
        let _ = format!("{stmt:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ForStmt
// ─────────────────────────────────────────────────────────────────────────────

mod for_stmt_tests {
    use super::*;

    #[test]
    fn test_for_stmt_no_type_hint() {
        let s = ForStmt {
            variable: spd("i".to_string()),
            type_hint: None,
            iterable: name_expr("items"),
            body: vec![pass_stmt()],
        };
        assert_eq!(s.variable.value, "i");
        assert!(s.type_hint.is_none());
    }

    #[test]
    fn test_for_stmt_with_type_hint() {
        let s = ForStmt {
            variable: spd("item".to_string()),
            type_hint: Some(TypeExpr::Named(spd("Node".to_string()))),
            iterable: name_expr("nodes"),
            body: vec![pass_stmt()],
        };
        assert_eq!(s.type_hint.as_ref().unwrap().name(), "Node");
    }

    #[test]
    fn test_for_stmt_body_accessible() {
        let s = ForStmt {
            variable: spd("x".to_string()),
            type_hint: None,
            iterable: name_expr("range"),
            body: vec![pass_stmt(), pass_stmt()],
        };
        assert_eq!(s.body.len(), 2);
    }

    #[test]
    fn test_for_stmt_debug_clone_eq() {
        let s = ForStmt {
            variable: spd("n".to_string()),
            type_hint: None,
            iterable: name_expr("list"),
            body: vec![],
        };
        let c = s.clone();
        assert_eq!(s, c);
        let _ = format!("{s:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// WhileStmt
// ─────────────────────────────────────────────────────────────────────────────

mod while_stmt_tests {
    use super::*;

    #[test]
    fn test_while_stmt_basic() {
        let s = WhileStmt { condition: bool_expr(true), body: vec![pass_stmt()] };
        assert!(!s.body.is_empty());
    }

    #[test]
    fn test_while_stmt_empty_body() {
        let s = WhileStmt { condition: bool_expr(false), body: vec![] };
        assert!(s.body.is_empty());
    }

    #[test]
    fn test_while_stmt_condition_stored() {
        let s = WhileStmt { condition: name_expr("running"), body: vec![] };
        assert!(matches!(s.condition.kind, ExprKind::Name(_)));
    }

    #[test]
    fn test_while_stmt_debug_clone_eq() {
        let s = WhileStmt { condition: bool_expr(false), body: vec![] };
        let c = s.clone();
        assert_eq!(s, c);
        let _ = format!("{s:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// MatchStmt / MatchArm / MatchPattern
// ─────────────────────────────────────────────────────────────────────────────

mod match_stmt_tests {
    use super::*;

    #[test]
    fn test_match_pattern_wildcard() {
        let p = MatchPattern::Wildcard;
        assert!(matches!(p, MatchPattern::Wildcard));
    }

    #[test]
    fn test_match_pattern_literal_int() {
        let p = MatchPattern::Literal(int_expr(1));
        assert!(matches!(p, MatchPattern::Literal(_)));
    }

    #[test]
    fn test_match_pattern_literal_string() {
        let p = MatchPattern::Literal(Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::StringLit("hello".to_string()),
        });
        assert!(matches!(p, MatchPattern::Literal(_)));
    }

    #[test]
    fn test_match_pattern_literal_bool() {
        let p = MatchPattern::Literal(bool_expr(true));
        assert!(matches!(p, MatchPattern::Literal(_)));
    }

    #[test]
    fn test_match_pattern_binding_inferred_type_none() {
        let p = MatchPattern::Binding { name: spd("x".to_string()), inferred_type: None };
        if let MatchPattern::Binding { name, inferred_type } = &p {
            assert_eq!(name.value, "x");
            assert!(inferred_type.is_none());
        } else {
            panic!("expected Binding");
        }
    }

    #[test]
    fn test_match_pattern_binding_inferred_type_settable() {
        let p = MatchPattern::Binding {
            name: spd("v".to_string()),
            inferred_type: Some(InferredType::Int),
        };
        if let MatchPattern::Binding { inferred_type, .. } = &p {
            assert_eq!(*inferred_type, Some(InferredType::Int));
        }
    }

    #[test]
    fn test_match_pattern_enum_variant() {
        let p = MatchPattern::EnumVariant {
            enum_name: spd("State".to_string()),
            variant: spd("IDLE".to_string()),
        };
        if let MatchPattern::EnumVariant { enum_name, variant } = &p {
            assert_eq!(enum_name.value, "State");
            assert_eq!(variant.value, "IDLE");
        } else {
            panic!("expected EnumVariant");
        }
    }

    #[test]
    fn test_match_pattern_array() {
        let p = MatchPattern::Array(vec![
            MatchPattern::Wildcard,
            MatchPattern::Literal(int_expr(1)),
        ]);
        if let MatchPattern::Array(pats) = &p {
            assert_eq!(pats.len(), 2);
        } else {
            panic!("expected Array");
        }
    }

    #[test]
    fn test_match_pattern_array_empty() {
        let p = MatchPattern::Array(vec![]);
        if let MatchPattern::Array(pats) = &p {
            assert!(pats.is_empty());
        }
    }

    #[test]
    fn test_match_pattern_alternative() {
        let p = MatchPattern::Alternative(vec![
            MatchPattern::Literal(int_expr(1)),
            MatchPattern::Literal(int_expr(2)),
            MatchPattern::Literal(int_expr(3)),
        ]);
        if let MatchPattern::Alternative(pats) = &p {
            assert_eq!(pats.len(), 3);
        } else {
            panic!("expected Alternative");
        }
    }

    #[test]
    fn test_match_arm_no_guard() {
        let arm = MatchArm {
            span: sp(),
            pattern: MatchPattern::Wildcard,
            guard: None,
            body: vec![pass_stmt()],
        };
        assert!(arm.guard.is_none());
    }

    #[test]
    fn test_match_arm_with_guard() {
        let arm = MatchArm {
            span: sp(),
            pattern: MatchPattern::Wildcard,
            guard: Some(bool_expr(true)),
            body: vec![pass_stmt()],
        };
        assert!(arm.guard.is_some());
    }

    #[test]
    fn test_match_stmt_multiple_arms() {
        let stmt = MatchStmt {
            value: name_expr("state"),
            arms: vec![
                MatchArm {
                    span: sp(),
                    pattern: MatchPattern::Literal(int_expr(0)),
                    guard: None,
                    body: vec![pass_stmt()],
                },
                MatchArm {
                    span: sp(),
                    pattern: MatchPattern::Wildcard,
                    guard: None,
                    body: vec![pass_stmt()],
                },
            ],
        };
        assert_eq!(stmt.arms.len(), 2);
    }

    #[test]
    fn test_match_pattern_debug_clone_eq() {
        let p = MatchPattern::Wildcard;
        let c = p.clone();
        assert_eq!(p, c);
        let _ = format!("{p:?}");
    }

    #[test]
    fn test_match_arm_debug_clone_eq() {
        let arm = MatchArm {
            span: sp(),
            pattern: MatchPattern::Wildcard,
            guard: None,
            body: vec![],
        };
        let c = arm.clone();
        assert_eq!(arm, c);
        let _ = format!("{arm:?}");
    }

    // TEST-5: empty arms is structurally valid (e.g. after error recovery)
    #[test]
    fn test_match_stmt_no_arms() {
        let stmt = MatchStmt { value: name_expr("x"), arms: vec![] };
        assert!(stmt.arms.is_empty());
        let _ = stmt.clone();
    }

    // TEST-4: non-trivial sub-patterns inside Array
    #[test]
    fn test_match_pattern_array_with_binding_sub_pattern() {
        let p = MatchPattern::Array(vec![
            MatchPattern::Binding { name: spd("head".to_string()), inferred_type: None },
            MatchPattern::Wildcard,
        ]);
        if let MatchPattern::Array(pats) = &p {
            assert_eq!(pats.len(), 2);
            assert!(matches!(pats[0], MatchPattern::Binding { .. }));
        } else {
            panic!("expected Array");
        }
    }

    #[test]
    fn test_match_pattern_array_with_enum_variant_sub_pattern() {
        let p = MatchPattern::Array(vec![
            MatchPattern::EnumVariant {
                enum_name: spd("State".to_string()),
                variant: spd("IDLE".to_string()),
            },
            MatchPattern::Literal(int_expr(0)),
        ]);
        if let MatchPattern::Array(pats) = &p {
            assert_eq!(pats.len(), 2);
            assert!(matches!(pats[0], MatchPattern::EnumVariant { .. }));
        } else {
            panic!("expected Array");
        }
    }

    #[test]
    fn test_match_pattern_nested_array() {
        let inner = MatchPattern::Array(vec![MatchPattern::Wildcard]);
        let outer = MatchPattern::Array(vec![inner, MatchPattern::Literal(int_expr(1))]);
        if let MatchPattern::Array(pats) = &outer {
            assert_eq!(pats.len(), 2);
            assert!(matches!(pats[0], MatchPattern::Array(_)));
        } else {
            panic!("expected Array");
        }
    }

    // FLAW-4 fix: Rest variant
    #[test]
    fn test_match_pattern_rest() {
        let p = MatchPattern::Rest;
        assert!(matches!(p, MatchPattern::Rest));
        let c = p.clone();
        assert_eq!(p, c);
        let _ = format!("{p:?}");
    }

    #[test]
    fn test_match_pattern_array_with_rest() {
        // [first, ..] — any array starting with one element
        let p = MatchPattern::Array(vec![
            MatchPattern::Binding { name: spd("first".to_string()), inferred_type: None },
            MatchPattern::Rest,
        ]);
        if let MatchPattern::Array(pats) = &p {
            assert_eq!(pats.len(), 2);
            assert!(matches!(pats[1], MatchPattern::Rest));
        } else {
            panic!("expected Array");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AssignStmt / AugAssignStmt / AugAssignOp
// ─────────────────────────────────────────────────────────────────────────────

mod assign_tests {
    use super::*;

    #[test]
    fn test_assign_stmt_fields() {
        let s = AssignStmt { target: name_expr("x"), value: int_expr(10) };
        assert!(matches!(s.target.kind, ExprKind::Name(_)));
        assert!(matches!(s.value.kind, ExprKind::IntLit(10)));
    }

    #[test]
    fn test_assign_stmt_attribute_target() {
        let target = Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::Attribute(Box::new(name_expr("self")), spd("health".to_string())),
        };
        let s = AssignStmt { target, value: int_expr(100) };
        assert!(matches!(s.target.kind, ExprKind::Attribute(_, _)));
    }

    // TEST-3: subscript assignment target (arr[0] = val)
    #[test]
    fn test_assign_stmt_subscript_target() {
        let target = Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::Subscript(Box::new(name_expr("arr")), Box::new(int_expr(0))),
        };
        let s = AssignStmt { target, value: name_expr("val") };
        assert!(matches!(s.target.kind, ExprKind::Subscript(_, _)));
    }

    #[test]
    fn test_assign_stmt_debug_clone_eq() {
        let s = AssignStmt { target: name_expr("a"), value: int_expr(0) };
        let c = s.clone();
        assert_eq!(s, c);
        let _ = format!("{s:?}");
    }

    #[test]
    fn test_aug_assign_stmt_op_stored() {
        let s = AugAssignStmt { target: name_expr("x"), op: AugAssignOp::Add, value: int_expr(1) };
        assert_eq!(s.op, AugAssignOp::Add);
    }

    #[test]
    fn test_aug_assign_all_ten_ops_constructible() {
        let ops = [
            AugAssignOp::Add, AugAssignOp::Sub, AugAssignOp::Mul,
            AugAssignOp::Div, AugAssignOp::Mod,
            AugAssignOp::BitAnd, AugAssignOp::BitOr, AugAssignOp::BitXor,
            AugAssignOp::Shl, AugAssignOp::Shr,
        ];
        for op in ops {
            let s = AugAssignStmt { target: name_expr("v"), op: op.clone(), value: int_expr(2) };
            assert_eq!(s.op, op);
        }
    }

    #[test]
    fn test_aug_assign_op_debug_clone_eq() {
        let op = AugAssignOp::Mul;
        let c = op.clone();
        assert_eq!(op, c);
        let _ = format!("{op:?}");
    }

    #[test]
    fn test_aug_assign_ops_distinct() {
        assert_ne!(AugAssignOp::Add, AugAssignOp::Sub);
        assert_ne!(AugAssignOp::Shl, AugAssignOp::Shr);
        assert_ne!(AugAssignOp::BitAnd, AugAssignOp::BitOr);
        assert_ne!(AugAssignOp::Div, AugAssignOp::Mod);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// VarDecl
// ─────────────────────────────────────────────────────────────────────────────

mod var_decl_tests {
    use super::*;

    #[test]
    fn test_var_decl_minimal_all_none() {
        let v = VarDecl {
            name: spd("x".to_string()),
            type_hint: None,
            initializer: None,
            is_inferred: false,
            inferred_type: None,
        };
        assert_eq!(v.name.value, "x");
        assert!(v.type_hint.is_none());
        assert!(v.initializer.is_none());
        assert!(!v.is_inferred);
        assert!(v.inferred_type.is_none());
    }

    #[test]
    fn test_var_decl_with_type_and_initializer() {
        let v = VarDecl {
            name: spd("count".to_string()),
            type_hint: Some(TypeExpr::Named(spd("int".to_string()))),
            initializer: Some(int_expr(0)),
            is_inferred: false,
            inferred_type: None,
        };
        assert_eq!(v.type_hint.as_ref().unwrap().name(), "int");
        assert!(v.initializer.is_some());
    }

    #[test]
    fn test_var_decl_inferred_form_walrus() {
        // var speed := 200.0
        let v = VarDecl {
            name: spd("speed".to_string()),
            type_hint: None,
            initializer: Some(Expr {
                span: sp(),
                inferred_type: None,
                kind: ExprKind::FloatLit(200.0),
            }),
            is_inferred: true,
            inferred_type: None,
        };
        assert!(v.is_inferred);
        assert!(v.type_hint.is_none());
        assert!(v.initializer.is_some());
    }

    #[test]
    fn test_var_decl_typed_no_initializer() {
        // var x: int  (no default)
        let v = VarDecl {
            name: spd("x".to_string()),
            type_hint: Some(TypeExpr::Named(spd("int".to_string()))),
            initializer: None,
            is_inferred: false,
            inferred_type: None,
        };
        assert!(v.type_hint.is_some());
        assert!(v.initializer.is_none());
        assert!(!v.is_inferred);
    }

    #[test]
    fn test_var_decl_inferred_type_settable() {
        let mut v = VarDecl {
            name: spd("n".to_string()),
            type_hint: None,
            initializer: None,
            is_inferred: false,
            inferred_type: None,
        };
        v.inferred_type = Some(InferredType::Bool);
        assert_eq!(v.inferred_type, Some(InferredType::Bool));
    }

    #[test]
    fn test_var_decl_debug_clone_eq() {
        let v = VarDecl {
            name: spd("x".to_string()),
            type_hint: None,
            initializer: None,
            is_inferred: false,
            inferred_type: None,
        };
        let c = v.clone();
        assert_eq!(v, c);
        let _ = format!("{v:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Expr / ExprKind — all variants
// ─────────────────────────────────────────────────────────────────────────────

mod expr_tests {
    use super::*;

    fn expr(kind: ExprKind) -> Expr {
        Expr { span: sp(), inferred_type: None, kind }
    }

    // Literals
    #[test]
    fn test_expr_int_lit_positive() {
        let e = expr(ExprKind::IntLit(42));
        assert!(matches!(e.kind, ExprKind::IntLit(42)));
        assert!(e.inferred_type.is_none());
    }

    #[test]
    fn test_expr_int_lit_negative() {
        let e = expr(ExprKind::IntLit(-7));
        assert!(matches!(e.kind, ExprKind::IntLit(-7)));
    }

    #[test]
    fn test_expr_int_lit_zero() {
        let e = expr(ExprKind::IntLit(0));
        assert!(matches!(e.kind, ExprKind::IntLit(0)));
    }

    #[test]
    fn test_expr_float_lit() {
        let e = expr(ExprKind::FloatLit(3.14));
        if let ExprKind::FloatLit(v) = e.kind {
            assert!((v - 3.14).abs() < 1e-9);
        } else {
            panic!("expected FloatLit");
        }
    }

    #[test]
    fn test_expr_string_lit() {
        let e = expr(ExprKind::StringLit("hello world".to_string()));
        if let ExprKind::StringLit(s) = &e.kind {
            assert_eq!(s, "hello world");
        }
    }

    #[test]
    fn test_expr_string_lit_empty() {
        let e = expr(ExprKind::StringLit(String::new()));
        if let ExprKind::StringLit(s) = &e.kind {
            assert!(s.is_empty());
        }
    }

    #[test]
    fn test_expr_bool_lit_true() {
        let e = expr(ExprKind::BoolLit(true));
        assert!(matches!(e.kind, ExprKind::BoolLit(true)));
    }

    #[test]
    fn test_expr_bool_lit_false() {
        let e = expr(ExprKind::BoolLit(false));
        assert!(matches!(e.kind, ExprKind::BoolLit(false)));
    }

    #[test]
    fn test_expr_null() {
        let e = expr(ExprKind::Null);
        assert!(matches!(e.kind, ExprKind::Null));
    }

    // Names
    #[test]
    fn test_expr_name() {
        let e = expr(ExprKind::Name("my_var".to_string()));
        if let ExprKind::Name(n) = &e.kind {
            assert_eq!(n, "my_var");
        }
    }

    #[test]
    fn test_expr_self_expr() {
        let e = expr(ExprKind::SelfExpr);
        assert!(matches!(e.kind, ExprKind::SelfExpr));
    }

    #[test]
    fn test_expr_super_expr() {
        let e = expr(ExprKind::SuperExpr);
        assert!(matches!(e.kind, ExprKind::SuperExpr));
    }

    // Access
    #[test]
    fn test_expr_attribute() {
        let e = expr(ExprKind::Attribute(
            Box::new(expr(ExprKind::SelfExpr)),
            spd("health".to_string()),
        ));
        if let ExprKind::Attribute(obj, attr) = &e.kind {
            assert!(matches!(obj.kind, ExprKind::SelfExpr));
            assert_eq!(attr.value, "health");
        }
    }

    #[test]
    fn test_expr_subscript() {
        let e = expr(ExprKind::Subscript(
            Box::new(name_expr("items")),
            Box::new(int_expr(0)),
        ));
        if let ExprKind::Subscript(arr, idx) = &e.kind {
            assert!(matches!(arr.kind, ExprKind::Name(_)));
            assert!(matches!(idx.kind, ExprKind::IntLit(0)));
        }
    }

    // Call
    #[test]
    fn test_expr_call_no_args_no_kwargs() {
        let e = expr(ExprKind::Call {
            callee: Box::new(name_expr("do_something")),
            args: vec![],
            kwargs: vec![],
        });
        if let ExprKind::Call { args, kwargs, .. } = &e.kind {
            assert!(args.is_empty());
            assert!(kwargs.is_empty());
        }
    }

    #[test]
    fn test_expr_call_with_positional_args() {
        let e = expr(ExprKind::Call {
            callee: Box::new(name_expr("print")),
            args: vec![
                expr(ExprKind::StringLit("hello".to_string())),
                int_expr(42),
            ],
            kwargs: vec![],
        });
        if let ExprKind::Call { args, .. } = &e.kind {
            assert_eq!(args.len(), 2);
        }
    }

    #[test]
    fn test_expr_call_with_kwargs() {
        let e = expr(ExprKind::Call {
            callee: Box::new(name_expr("create")),
            args: vec![],
            kwargs: vec![("from".to_string(), int_expr(0))],
        });
        if let ExprKind::Call { kwargs, .. } = &e.kind {
            assert_eq!(kwargs.len(), 1);
            assert_eq!(kwargs[0].0, "from");
        }
    }

    #[test]
    fn test_expr_call_method_on_object() {
        // node.get_child(0)
        let receiver = expr(ExprKind::Attribute(
            Box::new(name_expr("node")),
            spd("get_child".to_string()),
        ));
        let e = expr(ExprKind::Call {
            callee: Box::new(receiver),
            args: vec![int_expr(0)],
            kwargs: vec![],
        });
        assert!(matches!(e.kind, ExprKind::Call { .. }));
    }

    // Operators
    #[test]
    fn test_expr_bin_op_add() {
        let e = expr(ExprKind::BinOp(
            Box::new(name_expr("a")),
            BinOp::Add,
            Box::new(int_expr(1)),
        ));
        if let ExprKind::BinOp(_, op, _) = &e.kind {
            assert_eq!(*op, BinOp::Add);
        }
    }

    #[test]
    fn test_expr_bin_op_comparison() {
        let e = expr(ExprKind::BinOp(
            Box::new(name_expr("hp")),
            BinOp::Le,
            Box::new(int_expr(0)),
        ));
        if let ExprKind::BinOp(_, op, _) = &e.kind {
            assert_eq!(*op, BinOp::Le);
        }
    }

    #[test]
    fn test_expr_unary_neg() {
        let e = expr(ExprKind::UnaryOp(UnaryOp::Neg, Box::new(int_expr(5))));
        if let ExprKind::UnaryOp(op, inner) = &e.kind {
            assert_eq!(*op, UnaryOp::Neg);
            assert!(matches!(inner.kind, ExprKind::IntLit(5)));
        }
    }

    #[test]
    fn test_expr_unary_not() {
        let e = expr(ExprKind::UnaryOp(UnaryOp::Not, Box::new(bool_expr(true))));
        if let ExprKind::UnaryOp(op, _) = &e.kind {
            assert_eq!(*op, UnaryOp::Not);
        }
    }

    #[test]
    fn test_expr_unary_bit_not() {
        let e = expr(ExprKind::UnaryOp(UnaryOp::BitNot, Box::new(int_expr(0xFF))));
        if let ExprKind::UnaryOp(op, _) = &e.kind {
            assert_eq!(*op, UnaryOp::BitNot);
        }
    }

    // GDScript-specific
    #[test]
    fn test_expr_await() {
        let e = expr(ExprKind::Await(Box::new(name_expr("signal_fired"))));
        if let ExprKind::Await(inner) = &e.kind {
            assert!(matches!(inner.kind, ExprKind::Name(_)));
        }
    }

    #[test]
    fn test_expr_ternary_fields() {
        let e = expr(ExprKind::Ternary {
            condition: Box::new(bool_expr(true)),
            then_expr: Box::new(int_expr(1)),
            else_expr: Box::new(int_expr(0)),
        });
        if let ExprKind::Ternary { condition, then_expr, else_expr } = &e.kind {
            assert!(matches!(condition.kind, ExprKind::BoolLit(true)));
            assert!(matches!(then_expr.kind, ExprKind::IntLit(1)));
            assert!(matches!(else_expr.kind, ExprKind::IntLit(0)));
        } else {
            panic!("expected Ternary");
        }
    }

    #[test]
    fn test_expr_lambda_no_params() {
        let ret = Stmt { span: sp(), kind: StmtKind::Return(Some(int_expr(42))) };
        let e = expr(ExprKind::Lambda {
            params: vec![],
            body: vec![ret],
            is_coroutine: false,
        });
        if let ExprKind::Lambda { params, body, is_coroutine } = &e.kind {
            assert!(params.is_empty());
            assert_eq!(body.len(), 1);
            assert!(matches!(body[0].kind, StmtKind::Return(Some(_))));
            assert!(!is_coroutine);
        }
    }

    #[test]
    fn test_expr_lambda_with_params() {
        let param = Param {
            span: sp(),
            name: spd("x".to_string()),
            type_hint: None,
            default_value: None,
            inferred_type: None,
        };
        let ret = Stmt { span: sp(), kind: StmtKind::Return(Some(name_expr("x"))) };
        let e = expr(ExprKind::Lambda {
            params: vec![param],
            body: vec![ret],
            is_coroutine: false,
        });
        if let ExprKind::Lambda { params, .. } = &e.kind {
            assert_eq!(params.len(), 1);
            assert_eq!(params[0].name.value, "x");
        }
    }

    #[test]
    fn test_lambda_with_await_body() {
        // lambda whose body contains an Await — is_coroutine must be true
        let await_expr = Expr {
            span: sp(),
            inferred_type: None,
            kind: ExprKind::Await(Box::new(name_expr("signal_timeout"))),
        };
        let await_stmt = Stmt { span: sp(), kind: StmtKind::ExprStmt(await_expr) };
        let e = expr(ExprKind::Lambda {
            params: vec![],
            body: vec![await_stmt],
            is_coroutine: true,
        });
        if let ExprKind::Lambda { body, is_coroutine, .. } = &e.kind {
            assert_eq!(body.len(), 1);
            assert!(matches!(body[0].kind, StmtKind::ExprStmt(_)));
            assert!(*is_coroutine);
        } else {
            panic!("expected Lambda");
        }
    }

    #[test]
    fn test_lambda_body_is_vec_stmt_supports_var_decl() {
        // lambda with multi-statement body: var y = x * 2; return y
        let var_stmt = Stmt {
            span: sp(),
            kind: StmtKind::VarDecl(VarDecl {
                name: spd("y".to_string()),
                type_hint: None,
                initializer: Some(Expr {
                    span: sp(),
                    inferred_type: None,
                    kind: ExprKind::BinOp(
                        Box::new(name_expr("x")),
                        BinOp::Mul,
                        Box::new(int_expr(2)),
                    ),
                }),
                is_inferred: false,
                inferred_type: None,
            }),
        };
        let ret_stmt = Stmt { span: sp(), kind: StmtKind::Return(Some(name_expr("y"))) };
        let e = expr(ExprKind::Lambda {
            params: vec![],
            body: vec![var_stmt, ret_stmt],
            is_coroutine: false,
        });
        if let ExprKind::Lambda { body, .. } = &e.kind {
            assert_eq!(body.len(), 2);
            assert!(matches!(body[0].kind, StmtKind::VarDecl(_)));
            assert!(matches!(body[1].kind, StmtKind::Return(_)));
        } else {
            panic!("expected Lambda");
        }
    }

    // Compound literals
    #[test]
    fn test_expr_array_empty() {
        let e = expr(ExprKind::Array(vec![]));
        if let ExprKind::Array(elems) = &e.kind {
            assert!(elems.is_empty());
        }
    }

    #[test]
    fn test_expr_array_with_elements() {
        let e = expr(ExprKind::Array(vec![int_expr(1), int_expr(2), int_expr(3)]));
        if let ExprKind::Array(elems) = &e.kind {
            assert_eq!(elems.len(), 3);
        }
    }

    #[test]
    fn test_expr_dict_empty() {
        let e = expr(ExprKind::Dict(vec![]));
        if let ExprKind::Dict(pairs) = &e.kind {
            assert!(pairs.is_empty());
        }
    }

    #[test]
    fn test_expr_dict_with_pairs() {
        let e = expr(ExprKind::Dict(vec![
            (expr(ExprKind::StringLit("key".to_string())), int_expr(1)),
            (expr(ExprKind::StringLit("other".to_string())), int_expr(2)),
        ]));
        if let ExprKind::Dict(pairs) = &e.kind {
            assert_eq!(pairs.len(), 2);
        }
    }

    // Node shorthands
    #[test]
    fn test_expr_get_node() {
        let e = expr(ExprKind::GetNode(spd("Player/Sprite2D".to_string())));
        if let ExprKind::GetNode(path) = &e.kind {
            assert_eq!(path.value, "Player/Sprite2D");
        }
    }

    #[test]
    fn test_expr_unique_node() {
        let e = expr(ExprKind::UniqueNode(spd("HUD".to_string())));
        if let ExprKind::UniqueNode(name) = &e.kind {
            assert_eq!(name.value, "HUD");
        }
    }

    // inferred_type slot
    #[test]
    fn test_expr_inferred_type_none_by_default() {
        let e = int_expr(0);
        assert!(e.inferred_type.is_none());
    }

    #[test]
    fn test_expr_inferred_type_settable() {
        let mut e = int_expr(0);
        e.inferred_type = Some(InferredType::Int);
        assert_eq!(e.inferred_type, Some(InferredType::Int));
    }

    #[test]
    fn test_expr_inferred_type_class() {
        let mut e = name_expr("player");
        e.inferred_type = Some(InferredType::Class("Player".to_string()));
        if let Some(InferredType::Class(name)) = &e.inferred_type {
            assert_eq!(name, "Player");
        }
    }

    // Nested expressions
    #[test]
    fn test_expr_chained_attribute_access() {
        // self.node.position
        let self_e = expr(ExprKind::SelfExpr);
        let node = expr(ExprKind::Attribute(Box::new(self_e), spd("node".to_string())));
        let pos = expr(ExprKind::Attribute(Box::new(node), spd("position".to_string())));
        if let ExprKind::Attribute(inner, attr) = &pos.kind {
            assert_eq!(attr.value, "position");
            if let ExprKind::Attribute(_, inner_attr) = &inner.kind {
                assert_eq!(inner_attr.value, "node");
            } else {
                panic!("expected inner Attribute");
            }
        }
    }

    #[test]
    fn test_expr_nested_bin_op() {
        // (a + b) * c
        let add = expr(ExprKind::BinOp(
            Box::new(name_expr("a")),
            BinOp::Add,
            Box::new(name_expr("b")),
        ));
        let mul = expr(ExprKind::BinOp(
            Box::new(add),
            BinOp::Mul,
            Box::new(name_expr("c")),
        ));
        if let ExprKind::BinOp(_, op, _) = &mul.kind {
            assert_eq!(*op, BinOp::Mul);
        }
    }

    #[test]
    fn test_expr_debug_clone_eq() {
        let e = int_expr(7);
        let c = e.clone();
        assert_eq!(e, c);
        let _ = format!("{e:?}");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// BinOp — all 24 variants
// ─────────────────────────────────────────────────────────────────────────────

mod bin_op_tests {
    use super::*;

    fn check(op: BinOp) {
        let c = op.clone();
        assert_eq!(op, c);
        let _ = format!("{op:?}");
    }

    #[test] fn test_bin_op_add()     { check(BinOp::Add); }
    #[test] fn test_bin_op_sub()     { check(BinOp::Sub); }
    #[test] fn test_bin_op_mul()     { check(BinOp::Mul); }
    #[test] fn test_bin_op_div()     { check(BinOp::Div); }
    #[test] fn test_bin_op_mod()     { check(BinOp::Mod); }
    #[test] fn test_bin_op_pow()     { check(BinOp::Pow); }
    #[test] fn test_bin_op_eq()      { check(BinOp::Eq); }
    #[test] fn test_bin_op_ne()      { check(BinOp::Ne); }
    #[test] fn test_bin_op_lt()      { check(BinOp::Lt); }
    #[test] fn test_bin_op_gt()      { check(BinOp::Gt); }
    #[test] fn test_bin_op_le()      { check(BinOp::Le); }
    #[test] fn test_bin_op_ge()      { check(BinOp::Ge); }
    #[test] fn test_bin_op_and()     { check(BinOp::And); }
    #[test] fn test_bin_op_or()      { check(BinOp::Or); }
    #[test] fn test_bin_op_bit_and() { check(BinOp::BitAnd); }
    #[test] fn test_bin_op_bit_or()  { check(BinOp::BitOr); }
    #[test] fn test_bin_op_bit_xor() { check(BinOp::BitXor); }
    #[test] fn test_bin_op_shl()     { check(BinOp::Shl); }
    #[test] fn test_bin_op_shr()     { check(BinOp::Shr); }
    #[test] fn test_bin_op_is()      { check(BinOp::Is); }
    #[test] fn test_bin_op_is_not()  { check(BinOp::IsNot); }
    #[test] fn test_bin_op_in()      { check(BinOp::In); }
    #[test] fn test_bin_op_not_in()  { check(BinOp::NotIn); }
    #[test] fn test_bin_op_as()      { check(BinOp::As); }

    #[test]
    fn test_bin_op_distinct_variants() {
        assert_ne!(BinOp::Add, BinOp::Sub);
        assert_ne!(BinOp::And, BinOp::Or);
        assert_ne!(BinOp::Is, BinOp::IsNot);
        assert_ne!(BinOp::In, BinOp::NotIn);
        assert_ne!(BinOp::Eq, BinOp::Ne);
        assert_ne!(BinOp::Lt, BinOp::Gt);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// UnaryOp
// ─────────────────────────────────────────────────────────────────────────────

mod unary_op_tests {
    use super::*;

    #[test] fn test_unary_neg()     { let op = UnaryOp::Neg;    assert_eq!(op.clone(), op); let _ = format!("{op:?}"); }
    #[test] fn test_unary_not()     { let op = UnaryOp::Not;    assert_eq!(op.clone(), op); let _ = format!("{op:?}"); }
    #[test] fn test_unary_bit_not() { let op = UnaryOp::BitNot; assert_eq!(op.clone(), op); let _ = format!("{op:?}"); }

    #[test]
    fn test_unary_op_all_distinct() {
        assert_ne!(UnaryOp::Neg, UnaryOp::Not);
        assert_ne!(UnaryOp::Not, UnaryOp::BitNot);
        assert_ne!(UnaryOp::Neg, UnaryOp::BitNot);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AugAssignOp — ten variants
// ─────────────────────────────────────────────────────────────────────────────

mod aug_assign_op_tests {
    use super::*;

    fn check(op: AugAssignOp) {
        let c = op.clone();
        assert_eq!(op, c);
        let _ = format!("{op:?}");
    }

    #[test] fn test_aug_add()     { check(AugAssignOp::Add); }
    #[test] fn test_aug_sub()     { check(AugAssignOp::Sub); }
    #[test] fn test_aug_mul()     { check(AugAssignOp::Mul); }
    #[test] fn test_aug_div()     { check(AugAssignOp::Div); }
    #[test] fn test_aug_mod()     { check(AugAssignOp::Mod); }
    #[test] fn test_aug_bit_and() { check(AugAssignOp::BitAnd); }
    #[test] fn test_aug_bit_or()  { check(AugAssignOp::BitOr); }
    #[test] fn test_aug_bit_xor() { check(AugAssignOp::BitXor); }
    #[test] fn test_aug_shl()     { check(AugAssignOp::Shl); }
    #[test] fn test_aug_shr()     { check(AugAssignOp::Shr); }

    #[test]
    fn test_aug_assign_op_distinct() {
        assert_ne!(AugAssignOp::Add, AugAssignOp::Sub);
        assert_ne!(AugAssignOp::Shl, AugAssignOp::Shr);
        assert_ne!(AugAssignOp::BitAnd, AugAssignOp::BitOr);
        assert_ne!(AugAssignOp::Div, AugAssignOp::Mod);
    }
}
