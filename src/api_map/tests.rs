//! Exhaustive unit tests for the `api_map` module.
//!
//! Tests are written against the specification in `docs/api/api-map.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use super::{ApiMap, MappedCall};
use crate::shared::InferredType;
use crate::backends::rust_gdext::RustGdextApiMap;

// ─────────────────────────────────────────────────────────────────────────────
// Mock ApiMap — verifies that the trait can be implemented and used generically
// ─────────────────────────────────────────────────────────────────────────────

struct MockApiMap {
    free_call_result: Option<MappedCall>,
    method_call_result: Option<MappedCall>,
}

impl MockApiMap {
    fn always_some(expr: &str) -> Self {
        Self {
            free_call_result: Some(MappedCall::new(expr)),
            method_call_result: Some(MappedCall::new(expr)),
        }
    }

    fn always_none() -> Self {
        Self {
            free_call_result: None,
            method_call_result: None,
        }
    }
}

impl ApiMap for MockApiMap {
    fn map_free_call(&self, _name: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
        self.free_call_result.clone()
    }

    fn map_method_call(
        &self,
        _receiver_type: &InferredType,
        _method: &str,
        _arg_types: &[InferredType],
    ) -> Option<MappedCall> {
        self.method_call_result.clone()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// MappedCall — struct construction and field contract
// ─────────────────────────────────────────────────────────────────────────────

mod mapped_call {
    use super::*;

    #[test]
    fn test_new_sets_expression() {
        let mc = MappedCall::new("x.abs()");
        assert_eq!(mc.expression, "x.abs()");
    }

    #[test]
    fn test_new_has_empty_imports() {
        let mc = MappedCall::new("x.abs()");
        assert!(mc.required_imports.is_empty());
    }

    #[test]
    fn test_with_import_sets_expression() {
        let mc = MappedCall::with_import("rand::random::<i64>()", "use rand;");
        assert_eq!(mc.expression, "rand::random::<i64>()");
    }

    #[test]
    fn test_with_import_sets_single_import() {
        let mc = MappedCall::with_import("rand::random::<i64>()", "use rand;");
        assert_eq!(mc.required_imports.len(), 1);
        assert_eq!(mc.required_imports[0], "use rand;");
    }

    #[test]
    fn test_new_accepts_string_literal() {
        let mc = MappedCall::new("godot_print!()");
        assert_eq!(mc.expression, "godot_print!()");
    }

    #[test]
    fn test_new_accepts_owned_string() {
        let mc = MappedCall::new(String::from("x.len()"));
        assert_eq!(mc.expression, "x.len()");
    }

    #[test]
    fn test_with_import_accepts_owned_strings() {
        let mc = MappedCall::with_import(
            String::from("rand::random::<f64>()"),
            String::from("use rand;"),
        );
        assert_eq!(mc.expression, "rand::random::<f64>()");
        assert!(mc.required_imports.contains(&"use rand;".to_string()));
    }

    #[test]
    fn test_mapped_call_is_clone() {
        let mc = MappedCall::new("x.abs()");
        let cloned = mc.clone();
        assert_eq!(mc, cloned);
    }

    #[test]
    fn test_mapped_call_is_debug() {
        let mc = MappedCall::new("x.abs()");
        let s = format!("{:?}", mc);
        assert!(!s.is_empty());
    }

    #[test]
    fn test_mapped_call_partial_eq_same() {
        let a = MappedCall::new("x.abs()");
        let b = MappedCall::new("x.abs()");
        assert_eq!(a, b);
    }

    #[test]
    fn test_mapped_call_partial_eq_different_expression() {
        let a = MappedCall::new("x.abs()");
        let b = MappedCall::new("x.floor()");
        assert_ne!(a, b);
    }

    #[test]
    fn test_mapped_call_partial_eq_different_imports() {
        let a = MappedCall::with_import("expr", "use rand;");
        let b = MappedCall::with_import("expr", "use rand::Rng;");
        assert_ne!(a, b);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Mock trait wiring
// ─────────────────────────────────────────────────────────────────────────────

mod mock_api_map {
    use super::*;

    #[test]
    fn test_mock_returns_some_for_free_call() {
        let am = MockApiMap::always_some("foo()");
        let result = am.map_free_call("anything", &[]);
        assert!(result.is_some());
        assert_eq!(result.unwrap().expression, "foo()");
    }

    #[test]
    fn test_mock_returns_none_for_free_call() {
        let am = MockApiMap::always_none();
        assert!(am.map_free_call("anything", &[]).is_none());
    }

    #[test]
    fn test_mock_returns_some_for_method_call() {
        let am = MockApiMap::always_some("self.base().foo()");
        let result = am.map_method_call(
            &InferredType::Class("Node".into()),
            "foo",
            &[],
        );
        assert!(result.is_some());
    }

    #[test]
    fn test_mock_returns_none_for_method_call() {
        let am = MockApiMap::always_none();
        assert!(am.map_method_call(
            &InferredType::Class("Node".into()),
            "take_damage",
            &[],
        ).is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: print family
// ─────────────────────────────────────────────────────────────────────────────

mod free_print_family {
    use super::*;

    #[test]
    fn test_print_zero_args_returns_some() {
        assert!(RustGdextApiMap.map_free_call("print", &[]).is_some());
    }

    #[test]
    fn test_print_zero_args_expression_contains_godot_print() {
        let result = RustGdextApiMap.map_free_call("print", &[]).unwrap();
        assert!(result.expression.contains("godot_print!"));
    }

    #[test]
    fn test_print_single_arg_returns_some() {
        assert!(RustGdextApiMap.map_free_call("print", &[InferredType::Int]).is_some());
    }

    #[test]
    fn test_print_single_arg_expression_contains_godot_print() {
        let result = RustGdextApiMap.map_free_call("print", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains("godot_print!"));
    }

    #[test]
    fn test_print_single_arg_no_imports() {
        let result = RustGdextApiMap.map_free_call("print", &[InferredType::Int]).unwrap();
        assert!(result.required_imports.is_empty());
    }

    #[test]
    fn test_print_two_args_returns_some() {
        let result = RustGdextApiMap.map_free_call(
            "print",
            &[InferredType::Int, InferredType::GdString],
        );
        assert!(result.is_some());
    }

    #[test]
    fn test_print_two_args_expression_contains_godot_print() {
        let result = RustGdextApiMap.map_free_call(
            "print",
            &[InferredType::Int, InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("godot_print!"));
    }

    #[test]
    fn test_print_three_args_returns_some() {
        let result = RustGdextApiMap.map_free_call(
            "print",
            &[InferredType::Int, InferredType::Float, InferredType::Bool],
        );
        assert!(result.is_some());
    }

    #[test]
    fn test_printerr_returns_some() {
        assert!(RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).is_some());
    }

    #[test]
    fn test_printerr_expression_contains_godot_error() {
        let result = RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).unwrap();
        assert!(result.expression.contains("godot_error!"));
    }

    #[test]
    fn test_printerr_no_imports() {
        let result = RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).unwrap();
        assert!(result.required_imports.is_empty());
    }

    #[test]
    fn test_push_error_returns_some() {
        assert!(RustGdextApiMap.map_free_call("push_error", &[InferredType::GdString]).is_some());
    }

    #[test]
    fn test_push_error_expression_contains_godot_error() {
        let result = RustGdextApiMap.map_free_call("push_error", &[InferredType::GdString]).unwrap();
        assert!(result.expression.contains("godot_error!"));
    }

    #[test]
    fn test_push_warning_returns_some() {
        assert!(RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).is_some());
    }

    #[test]
    fn test_push_warning_expression_contains_godot_warn() {
        let result = RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).unwrap();
        assert!(result.expression.contains("godot_warn!"));
    }

    #[test]
    fn test_push_warning_no_imports() {
        let result = RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).unwrap();
        assert!(result.required_imports.is_empty());
    }

    #[test]
    fn test_push_error_no_imports() {
        let result = RustGdextApiMap.map_free_call("push_error", &[InferredType::GdString]).unwrap();
        assert!(result.required_imports.is_empty());
    }

    #[test]
    fn test_printerr_two_args_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "printerr",
            &[InferredType::GdString, InferredType::Int],
        ).is_some());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: len
// ─────────────────────────────────────────────────────────────────────────────

mod free_len {
    use super::*;

    #[test]
    fn test_len_untyped_array_returns_some() {
        assert!(RustGdextApiMap.map_free_call("len", &[InferredType::UntypedArray]).is_some());
    }

    #[test]
    fn test_len_expression_contains_len_method() {
        let result = RustGdextApiMap.map_free_call("len", &[InferredType::UntypedArray]).unwrap();
        assert!(result.expression.contains(".len()"));
    }

    #[test]
    fn test_len_typed_array_returns_some() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Int));
        assert!(RustGdextApiMap.map_free_call("len", &[ty]).is_some());
    }

    #[test]
    fn test_len_gstring_returns_some() {
        assert!(RustGdextApiMap.map_free_call("len", &[InferredType::GdString]).is_some());
    }

    #[test]
    fn test_len_no_imports() {
        let result = RustGdextApiMap.map_free_call("len", &[InferredType::UntypedArray]).unwrap();
        assert!(result.required_imports.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: range variants
// ─────────────────────────────────────────────────────────────────────────────

mod free_range {
    use super::*;

    #[test]
    fn test_range_one_arg_returns_some() {
        assert!(RustGdextApiMap.map_free_call("range", &[InferredType::Int]).is_some());
    }

    #[test]
    fn test_range_one_arg_expression_contains_range_operator() {
        let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains(".."));
    }

    #[test]
    fn test_range_one_arg_expression_starts_with_zero() {
        let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains("0.."));
    }

    #[test]
    fn test_range_two_args_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "range",
            &[InferredType::Int, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_range_two_args_expression_contains_range_operator() {
        let result = RustGdextApiMap.map_free_call(
            "range",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains(".."));
    }

    #[test]
    fn test_range_three_args_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "range",
            &[InferredType::Int, InferredType::Int, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_range_three_args_expression_contains_step_by() {
        let result = RustGdextApiMap.map_free_call(
            "range",
            &[InferredType::Int, InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains("step_by"));
    }

    #[test]
    fn test_range_no_imports() {
        let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]).unwrap();
        assert!(result.required_imports.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: scalar math
// ─────────────────────────────────────────────────────────────────────────────

mod free_scalar_math {
    use super::*;

    #[test]
    fn test_abs_returns_some() {
        assert!(RustGdextApiMap.map_free_call("abs", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_abs_expression_contains_abs_method() {
        let result = RustGdextApiMap.map_free_call("abs", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".abs()"));
    }

    #[test]
    fn test_min_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "min",
            &[InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_min_expression_contains_min_method() {
        let result = RustGdextApiMap.map_free_call(
            "min",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".min("));
    }

    #[test]
    fn test_max_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "max",
            &[InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_max_expression_contains_max_method() {
        let result = RustGdextApiMap.map_free_call(
            "max",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".max("));
    }

    #[test]
    fn test_clamp_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "clamp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_clamp_expression_contains_clamp_method() {
        let result = RustGdextApiMap.map_free_call(
            "clamp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".clamp("));
    }

    #[test]
    fn test_floor_returns_some() {
        assert!(RustGdextApiMap.map_free_call("floor", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_floor_expression_contains_floor_method() {
        let result = RustGdextApiMap.map_free_call("floor", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".floor()"));
    }

    #[test]
    fn test_ceil_returns_some() {
        assert!(RustGdextApiMap.map_free_call("ceil", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_ceil_expression_contains_ceil_method() {
        let result = RustGdextApiMap.map_free_call("ceil", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".ceil()"));
    }

    #[test]
    fn test_round_returns_some() {
        assert!(RustGdextApiMap.map_free_call("round", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_round_expression_contains_round_method() {
        let result = RustGdextApiMap.map_free_call("round", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".round()"));
    }

    #[test]
    fn test_sqrt_returns_some() {
        assert!(RustGdextApiMap.map_free_call("sqrt", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_sqrt_expression_contains_sqrt_method() {
        let result = RustGdextApiMap.map_free_call("sqrt", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".sqrt()"));
    }

    #[test]
    fn test_pow_float_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_pow_float_expression_contains_powf() {
        let result = RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".powf("));
    }

    #[test]
    fn test_pow_int_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Int, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_pow_int_expression_contains_powf() {
        // pow always uses .powf() — GDScript pow() always returns float
        let result = RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains(".powf("));
    }

    #[test]
    fn test_pow_int_expression_contains_f64_cast() {
        // int args are cast to f64: (base as f64).powf(exp as f64)
        let result = RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains("as f64"));
    }

    #[test]
    fn test_pow_float_int_uses_powf() {
        assert!(RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Float, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_pow_float_int_expression_contains_powf() {
        let result = RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Float, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains(".powf("));
    }

    #[test]
    fn test_pow_float_int_expression_contains_f64_cast() {
        // int exponent is cast: .powf(exp as f64)
        let result = RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Float, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains("as f64"));
    }

    #[test]
    fn test_pow_int_float_uses_powf() {
        // pow(Int, Float) — base is cast to f64
        let result = RustGdextApiMap.map_free_call(
            "pow",
            &[InferredType::Int, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".powf("));
    }

    #[test]
    fn test_math_functions_have_no_imports() {
        for name in ["abs", "floor", "ceil", "round", "sqrt"] {
            let result = RustGdextApiMap
                .map_free_call(name, &[InferredType::Float])
                .unwrap_or_else(|| panic!("{name} should return Some"));
            assert!(result.required_imports.is_empty(), "{name} should have no imports");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: trigonometry
// ─────────────────────────────────────────────────────────────────────────────

mod free_trig {
    use super::*;

    #[test]
    fn test_sin_returns_some() {
        assert!(RustGdextApiMap.map_free_call("sin", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_sin_expression_contains_sin_method() {
        let result = RustGdextApiMap.map_free_call("sin", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".sin()"));
    }

    #[test]
    fn test_cos_returns_some() {
        assert!(RustGdextApiMap.map_free_call("cos", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_cos_expression_contains_cos_method() {
        let result = RustGdextApiMap.map_free_call("cos", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".cos()"));
    }

    #[test]
    fn test_tan_returns_some() {
        assert!(RustGdextApiMap.map_free_call("tan", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_tan_expression_contains_tan_method() {
        let result = RustGdextApiMap.map_free_call("tan", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".tan()"));
    }

    #[test]
    fn test_atan2_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "atan2",
            &[InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_atan2_expression_contains_atan2_method() {
        let result = RustGdextApiMap.map_free_call(
            "atan2",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".atan2("));
    }

    #[test]
    fn test_trig_functions_have_no_imports() {
        for name in ["sin", "cos", "tan"] {
            let result = RustGdextApiMap
                .map_free_call(name, &[InferredType::Float])
                .unwrap_or_else(|| panic!("{name} should return Some"));
            assert!(result.required_imports.is_empty(), "{name} should have no imports");
        }
    }

    #[test]
    fn test_atan2_has_no_imports() {
        let result = RustGdextApiMap.map_free_call(
            "atan2",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.required_imports.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: angle conversion and misc math
// ─────────────────────────────────────────────────────────────────────────────

mod free_angle_misc {
    use super::*;

    #[test]
    fn test_deg_to_rad_returns_some() {
        assert!(RustGdextApiMap.map_free_call("deg_to_rad", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_deg_to_rad_expression_contains_to_radians() {
        let result = RustGdextApiMap.map_free_call("deg_to_rad", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".to_radians()"));
    }

    #[test]
    fn test_rad_to_deg_returns_some() {
        assert!(RustGdextApiMap.map_free_call("rad_to_deg", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rad_to_deg_expression_contains_to_degrees() {
        let result = RustGdextApiMap.map_free_call("rad_to_deg", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".to_degrees()"));
    }

    #[test]
    fn test_sign_returns_some() {
        assert!(RustGdextApiMap.map_free_call("sign", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_sign_expression_contains_signum() {
        let result = RustGdextApiMap.map_free_call("sign", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".signum()"));
    }

    #[test]
    fn test_is_nan_returns_some() {
        assert!(RustGdextApiMap.map_free_call("is_nan", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_is_nan_expression_contains_is_nan() {
        let result = RustGdextApiMap.map_free_call("is_nan", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains(".is_nan()"));
    }

    #[test]
    fn test_lerp_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "lerp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_lerp_expression_contains_multiplication() {
        // lerp(a, b, t) → {a} + ({b} - {a}) * {t}
        let result = RustGdextApiMap.map_free_call(
            "lerp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains("*"));
    }

    #[test]
    fn test_snapped_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "snapped",
            &[InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_snapped_expression_contains_round() {
        // snapped(x, step) → ({x} / {step}).round() * {step}
        let result = RustGdextApiMap.map_free_call(
            "snapped",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains(".round()"));
    }

    #[test]
    fn test_wrapi_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "wrapi",
            &[InferredType::Int, InferredType::Int, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_wrapi_expression_contains_rem_euclid() {
        let result = RustGdextApiMap.map_free_call(
            "wrapi",
            &[InferredType::Int, InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains("rem_euclid"));
    }

    #[test]
    fn test_wrapf_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "wrapf",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_wrapf_expression_contains_rem_euclid() {
        let result = RustGdextApiMap.map_free_call(
            "wrapf",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains("rem_euclid"));
    }

    #[test]
    fn test_misc_have_no_imports() {
        let cases: &[(&str, &[InferredType])] = &[
            ("is_nan",      &[InferredType::Float]),
            ("sign",        &[InferredType::Float]),
            ("deg_to_rad",  &[InferredType::Float]),
            ("rad_to_deg",  &[InferredType::Float]),
            ("lerp",        &[InferredType::Float, InferredType::Float, InferredType::Float]),
            ("snapped",     &[InferredType::Float, InferredType::Float]),
            ("wrapi",       &[InferredType::Int, InferredType::Int, InferredType::Int]),
            ("wrapf",       &[InferredType::Float, InferredType::Float, InferredType::Float]),
        ];
        for (name, args) in cases {
            let result = RustGdextApiMap
                .map_free_call(name, args)
                .unwrap_or_else(|| panic!("{name} should return Some"));
            assert!(result.required_imports.is_empty(), "{name} should have no imports");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: type conversion
// ─────────────────────────────────────────────────────────────────────────────

mod free_type_conversion {
    use super::*;

    #[test]
    fn test_str_returns_some() {
        assert!(RustGdextApiMap.map_free_call("str", &[InferredType::Int]).is_some());
    }

    #[test]
    fn test_str_expression_contains_to_string() {
        let result = RustGdextApiMap.map_free_call("str", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains(".to_string()"));
    }

    #[test]
    fn test_int_returns_some() {
        assert!(RustGdextApiMap.map_free_call("int", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_int_expression_contains_as_i64() {
        let result = RustGdextApiMap.map_free_call("int", &[InferredType::Float]).unwrap();
        assert!(result.expression.contains("as i64"));
    }

    #[test]
    fn test_float_returns_some() {
        assert!(RustGdextApiMap.map_free_call("float", &[InferredType::Int]).is_some());
    }

    #[test]
    fn test_float_expression_contains_as_f64() {
        let result = RustGdextApiMap.map_free_call("float", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains("as f64"));
    }

    #[test]
    fn test_typeof_returns_some() {
        assert!(RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).is_some());
    }

    #[test]
    fn test_typeof_expression_contains_get_type() {
        let result = RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).unwrap();
        assert!(result.expression.contains(".get_type()"));
    }

    #[test]
    fn test_is_instance_valid_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "is_instance_valid",
            &[InferredType::Class("Node".into())],
        ).is_some());
    }

    #[test]
    fn test_is_instance_valid_expression_contains_is_instance_valid() {
        let result = RustGdextApiMap.map_free_call(
            "is_instance_valid",
            &[InferredType::Class("Node".into())],
        ).unwrap();
        assert!(result.expression.contains(".is_instance_valid()"));
    }

    #[test]
    fn test_type_conversion_functions_have_no_imports() {
        let cases: &[(&str, &[InferredType])] = &[
            ("str",   &[InferredType::Int]),
            ("int",   &[InferredType::Float]),
            ("float", &[InferredType::Int]),
        ];
        for (name, args) in cases {
            let result = RustGdextApiMap
                .map_free_call(name, args)
                .unwrap_or_else(|| panic!("{name} should return Some"));
            assert!(result.required_imports.is_empty(), "{name} should have no imports");
        }
    }

    #[test]
    fn test_typeof_no_imports() {
        let result = RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).unwrap();
        assert!(result.required_imports.is_empty());
    }

    #[test]
    fn test_is_instance_valid_no_imports() {
        let result = RustGdextApiMap.map_free_call(
            "is_instance_valid",
            &[InferredType::Class("Node".into())],
        ).unwrap();
        assert!(result.required_imports.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: random functions (imports required)
// ─────────────────────────────────────────────────────────────────────────────

mod free_random {
    use super::*;

    #[test]
    fn test_randi_returns_some() {
        assert!(RustGdextApiMap.map_free_call("randi", &[]).is_some());
    }

    #[test]
    fn test_randi_expression_contains_rand_random_i64() {
        let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
        assert!(result.expression.contains("rand::random"));
        assert!(result.expression.contains("i64"));
    }

    #[test]
    fn test_randi_has_rand_import() {
        let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
        assert!(!result.required_imports.is_empty());
        assert!(result.required_imports.iter().any(|i| i.contains("rand")));
    }

    #[test]
    fn test_randf_returns_some() {
        assert!(RustGdextApiMap.map_free_call("randf", &[]).is_some());
    }

    #[test]
    fn test_randf_expression_contains_rand_random_f64() {
        let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
        assert!(result.expression.contains("rand::random"));
        assert!(result.expression.contains("f64"));
    }

    #[test]
    fn test_randf_has_rand_import() {
        let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
        assert!(!result.required_imports.is_empty());
        assert!(result.required_imports.iter().any(|i| i.contains("rand")));
    }

    #[test]
    fn test_randi_range_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "randi_range",
            &[InferredType::Int, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_randi_range_expression_contains_gen_range() {
        let result = RustGdextApiMap.map_free_call(
            "randi_range",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains("gen_range"));
    }

    #[test]
    fn test_randi_range_expression_contains_inclusive_range() {
        let result = RustGdextApiMap.map_free_call(
            "randi_range",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.expression.contains("..="));
    }

    #[test]
    fn test_randi_range_has_rand_rng_import() {
        let result = RustGdextApiMap.map_free_call(
            "randi_range",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert!(result.required_imports.iter().any(|i| i.contains("Rng")));
    }

    #[test]
    fn test_randf_range_returns_some() {
        assert!(RustGdextApiMap.map_free_call(
            "randf_range",
            &[InferredType::Float, InferredType::Float],
        ).is_some());
    }

    #[test]
    fn test_randf_range_expression_contains_gen_range() {
        let result = RustGdextApiMap.map_free_call(
            "randf_range",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.expression.contains("gen_range"));
    }

    #[test]
    fn test_randf_range_has_rand_rng_import() {
        let result = RustGdextApiMap.map_free_call(
            "randf_range",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert!(result.required_imports.iter().any(|i| i.contains("Rng")));
    }

    #[test]
    fn test_seed_returns_some() {
        assert!(RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).is_some());
    }

    #[test]
    fn test_seed_expression_contains_comment_noting_unsupported() {
        // seed() has no direct Rust rand equivalent; expression must document this
        let result = RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains("seed"));
    }

    #[test]
    fn test_randi_has_exact_rand_import() {
        let result = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
        assert_eq!(result.required_imports[0], "use rand;");
    }

    #[test]
    fn test_randf_has_exact_rand_import() {
        let result = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
        assert_eq!(result.required_imports[0], "use rand;");
    }

    #[test]
    fn test_randi_range_has_exact_rand_rng_import() {
        let result = RustGdextApiMap.map_free_call(
            "randi_range",
            &[InferredType::Int, InferredType::Int],
        ).unwrap();
        assert_eq!(result.required_imports[0], "use rand::Rng;");
    }

    #[test]
    fn test_randf_range_has_exact_rand_rng_import() {
        let result = RustGdextApiMap.map_free_call(
            "randf_range",
            &[InferredType::Float, InferredType::Float],
        ).unwrap();
        assert_eq!(result.required_imports[0], "use rand::Rng;");
    }

    #[test]
    fn test_seed_no_imports() {
        let result = RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).unwrap();
        assert!(result.required_imports.is_empty());
    }

    #[test]
    fn test_seed_expression_specificity() {
        let result = RustGdextApiMap.map_free_call("seed", &[InferredType::Int]).unwrap();
        assert!(result.expression.contains("not directly supported"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_free_call: unknown calls return None
// ─────────────────────────────────────────────────────────────────────────────

mod free_unknown {
    use super::*;

    #[test]
    fn test_unknown_function_returns_none() {
        assert!(RustGdextApiMap.map_free_call("my_custom_func", &[]).is_none());
    }

    #[test]
    fn test_user_defined_func_returns_none() {
        assert!(RustGdextApiMap.map_free_call("take_damage", &[InferredType::Int]).is_none());
    }

    #[test]
    fn test_empty_name_returns_none() {
        assert!(RustGdextApiMap.map_free_call("", &[]).is_none());
    }

    #[test]
    fn test_nearly_matching_name_returns_none() {
        // "prints" is not "print"
        assert!(RustGdextApiMap.map_free_call("prints", &[InferredType::Int]).is_none());
    }

    #[test]
    fn test_uppercase_name_returns_none() {
        // GDScript built-in names are lowercase
        assert!(RustGdextApiMap.map_free_call("Print", &[InferredType::Int]).is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_method_call: Node self-methods
//
// These fire when receiver_type is a Class that is NOT a known singleton.
// ─────────────────────────────────────────────────────────────────────────────

mod method_node_self {
    use super::*;

    fn player() -> InferredType {
        InferredType::Class("Player".into())
    }

    fn character_body() -> InferredType {
        InferredType::Class("CharacterBody2D".into())
    }

    #[test]
    fn test_get_node_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "get_node",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_get_node_expression_contains_base() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "get_node",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("self.base()"));
    }

    #[test]
    fn test_get_node_expression_contains_get_node_as() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "get_node",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("get_node_as"));
    }

    #[test]
    fn test_get_node_or_null_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "get_node_or_null",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_get_node_or_null_expression_contains_try_get_node_as() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "get_node_or_null",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("try_get_node_as"));
    }

    #[test]
    fn test_has_node_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "has_node",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_has_node_expression_contains_base_has_node() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "has_node",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("self.base()"));
        assert!(result.expression.contains("has_node"));
    }

    #[test]
    fn test_add_child_returns_some() {
        let node_type = InferredType::Class("Node".into());
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "add_child",
            &[node_type],
        ).is_some());
    }

    #[test]
    fn test_add_child_expression_contains_base_mut() {
        let node_type = InferredType::Class("Node".into());
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "add_child",
            &[node_type],
        ).unwrap();
        assert!(result.expression.contains("self.base_mut()"));
        assert!(result.expression.contains("add_child"));
    }

    #[test]
    fn test_remove_child_returns_some() {
        let node_type = InferredType::Class("Node".into());
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "remove_child",
            &[node_type],
        ).is_some());
    }

    #[test]
    fn test_remove_child_expression_contains_base_mut() {
        let node_type = InferredType::Class("Node".into());
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "remove_child",
            &[node_type],
        ).unwrap();
        assert!(result.expression.contains("self.base_mut()"));
        assert!(result.expression.contains("remove_child"));
    }

    #[test]
    fn test_queue_free_returns_some() {
        assert!(RustGdextApiMap.map_method_call(&player(), "queue_free", &[]).is_some());
    }

    #[test]
    fn test_queue_free_expression_contains_base_mut() {
        let result = RustGdextApiMap.map_method_call(&player(), "queue_free", &[]).unwrap();
        assert!(result.expression.contains("self.base_mut()"));
        assert!(result.expression.contains("queue_free()"));
    }

    #[test]
    fn test_get_parent_returns_some() {
        assert!(RustGdextApiMap.map_method_call(&player(), "get_parent", &[]).is_some());
    }

    #[test]
    fn test_get_parent_expression_contains_base_get_parent() {
        let result = RustGdextApiMap.map_method_call(&player(), "get_parent", &[]).unwrap();
        assert!(result.expression.contains("self.base()"));
        assert!(result.expression.contains("get_parent()"));
    }

    #[test]
    fn test_get_tree_returns_some() {
        assert!(RustGdextApiMap.map_method_call(&player(), "get_tree", &[]).is_some());
    }

    #[test]
    fn test_get_tree_expression_contains_base_get_tree() {
        let result = RustGdextApiMap.map_method_call(&player(), "get_tree", &[]).unwrap();
        assert!(result.expression.contains("self.base()"));
        assert!(result.expression.contains("get_tree()"));
    }

    #[test]
    fn test_get_viewport_returns_some() {
        assert!(RustGdextApiMap.map_method_call(&player(), "get_viewport", &[]).is_some());
    }

    #[test]
    fn test_get_viewport_expression_contains_base_get_viewport() {
        let result = RustGdextApiMap.map_method_call(&player(), "get_viewport", &[]).unwrap();
        assert!(result.expression.contains("self.base()"));
        assert!(result.expression.contains("get_viewport()"));
    }

    #[test]
    fn test_emit_signal_one_arg_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_emit_signal_expression_contains_base_mut() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("self.base_mut()"));
    }

    #[test]
    fn test_emit_signal_expression_contains_emit_signal() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("emit_signal"));
    }

    #[test]
    fn test_emit_signal_expression_contains_into_for_signal_name() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains(".into()"));
    }

    #[test]
    fn test_node_self_methods_work_for_characterbody2d_receiver() {
        // Node self-methods work for any Class receiver, not just "Player"
        assert!(RustGdextApiMap.map_method_call(
            &character_body(),
            "queue_free",
            &[],
        ).is_some());
    }

    #[test]
    fn test_has_node_expression_contains_into() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "has_node",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains(".into()"));
    }

    #[test]
    fn test_emit_signal_two_args_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString, InferredType::Variant],
        ).is_some());
    }

    #[test]
    fn test_emit_signal_two_args_expression_contains_to_variant() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString, InferredType::Variant],
        ).unwrap();
        assert!(result.expression.contains(".to_variant()"));
    }

    #[test]
    fn test_emit_signal_three_args_expression_contains_multiple_to_variant() {
        let result = RustGdextApiMap.map_method_call(
            &player(),
            "emit_signal",
            &[InferredType::GdString, InferredType::Variant, InferredType::Int],
        ).unwrap();
        // both data args should be converted
        let count = result.expression.matches(".to_variant()").count();
        assert!(count >= 2, "expected at least 2 .to_variant() calls, got {count}");
    }

    #[test]
    fn test_node_self_methods_have_no_imports() {
        let methods: &[(&str, &[InferredType])] = &[
            ("queue_free", &[]),
            ("get_parent", &[]),
            ("get_tree", &[]),
            ("get_viewport", &[]),
        ];
        for (method, args) in methods {
            let result = RustGdextApiMap
                .map_method_call(&player(), method, args)
                .unwrap_or_else(|| panic!("{method} should return Some"));
            assert!(result.required_imports.is_empty(), "{method} should have no imports");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_method_call: Input singleton
// ─────────────────────────────────────────────────────────────────────────────

mod method_input_singleton {
    use super::*;

    fn input() -> InferredType {
        InferredType::Class("Input".into())
    }

    #[test]
    fn test_is_action_pressed_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &input(),
            "is_action_pressed",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_is_action_pressed_expression_contains_singleton() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "is_action_pressed",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("Input::singleton()"));
    }

    #[test]
    fn test_is_action_pressed_expression_contains_method() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "is_action_pressed",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("is_action_pressed"));
    }

    #[test]
    fn test_is_action_just_pressed_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &input(),
            "is_action_just_pressed",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_is_action_just_pressed_expression_contains_singleton_and_method() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "is_action_just_pressed",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("Input::singleton()"));
        assert!(result.expression.contains("is_action_just_pressed"));
    }

    #[test]
    fn test_is_action_just_released_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &input(),
            "is_action_just_released",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_is_action_just_released_expression_contains_singleton_and_method() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "is_action_just_released",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("Input::singleton()"));
        assert!(result.expression.contains("is_action_just_released"));
    }

    #[test]
    fn test_get_axis_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &input(),
            "get_axis",
            &[InferredType::GdString, InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_get_axis_expression_contains_singleton_and_method() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "get_axis",
            &[InferredType::GdString, InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("Input::singleton()"));
        assert!(result.expression.contains("get_axis"));
    }

    #[test]
    fn test_get_vector_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &input(),
            "get_vector",
            &[
                InferredType::GdString,
                InferredType::GdString,
                InferredType::GdString,
                InferredType::GdString,
            ],
        ).is_some());
    }

    #[test]
    fn test_get_vector_expression_contains_singleton_and_method() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "get_vector",
            &[
                InferredType::GdString,
                InferredType::GdString,
                InferredType::GdString,
                InferredType::GdString,
            ],
        ).unwrap();
        assert!(result.expression.contains("Input::singleton()"));
        assert!(result.expression.contains("get_vector"));
    }

    #[test]
    fn test_get_action_strength_returns_some() {
        assert!(RustGdextApiMap.map_method_call(
            &input(),
            "get_action_strength",
            &[InferredType::GdString],
        ).is_some());
    }

    #[test]
    fn test_get_action_strength_expression_contains_singleton_and_method() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "get_action_strength",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains("Input::singleton()"));
        assert!(result.expression.contains("get_action_strength"));
    }

    #[test]
    fn test_is_action_pressed_expression_contains_into() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "is_action_pressed",
            &[InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains(".into()"));
    }

    #[test]
    fn test_get_axis_expression_contains_into() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "get_axis",
            &[InferredType::GdString, InferredType::GdString],
        ).unwrap();
        assert!(result.expression.contains(".into()"));
    }

    #[test]
    fn test_get_vector_expression_contains_into() {
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "get_vector",
            &[
                InferredType::GdString,
                InferredType::GdString,
                InferredType::GdString,
                InferredType::GdString,
            ],
        ).unwrap();
        assert!(result.expression.contains(".into()"));
    }

    #[test]
    fn test_input_receiver_unknown_singleton_method_falls_through_to_node_method() {
        // Class("Input") + a node self-method → fallthrough, returns Some
        let result = RustGdextApiMap.map_method_call(
            &input(),
            "queue_free",
            &[],
        );
        assert!(result.is_some(), "queue_free on Input receiver should fall through to node self-method");
        assert!(result.unwrap().expression.contains("self.base_mut()"));
    }

    #[test]
    fn test_input_singleton_methods_have_no_imports() {
        let methods: &[(&str, &[InferredType])] = &[
            ("is_action_pressed",      &[InferredType::GdString]),
            ("is_action_just_pressed", &[InferredType::GdString]),
            ("is_action_just_released",&[InferredType::GdString]),
            ("get_action_strength",    &[InferredType::GdString]),
        ];
        for (method, args) in methods {
            let result = RustGdextApiMap
                .map_method_call(&input(), method, args)
                .unwrap_or_else(|| panic!("{method} should return Some"));
            assert!(result.required_imports.is_empty(), "{method} should have no imports");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — map_method_call: unknown calls return None
// ─────────────────────────────────────────────────────────────────────────────

mod method_unknown {
    use super::*;

    #[test]
    fn test_unknown_method_on_class_returns_none() {
        assert!(RustGdextApiMap.map_method_call(
            &InferredType::Class("Player".into()),
            "take_damage",
            &[InferredType::Int],
        ).is_none());
    }

    #[test]
    fn test_unknown_method_on_input_returns_none() {
        // A method that doesn't exist on Input returns None
        assert!(RustGdextApiMap.map_method_call(
            &InferredType::Class("Input".into()),
            "nonexistent_method",
            &[],
        ).is_none());
    }

    #[test]
    fn test_unknown_method_on_int_type_returns_none() {
        assert!(RustGdextApiMap.map_method_call(
            &InferredType::Int,
            "some_method",
            &[],
        ).is_none());
    }

    #[test]
    fn test_known_free_name_is_not_a_method() {
        // "print" is a free function, not a method; unknown on class receiver
        assert!(RustGdextApiMap.map_method_call(
            &InferredType::Class("Node".into()),
            "print",
            &[InferredType::GdString],
        ).is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ApiMap as trait object (Send + Sync)
// ─────────────────────────────────────────────────────────────────────────────

mod trait_object_usage {
    use super::*;

    #[test]
    fn test_rust_gdext_api_map_usable_as_box_dyn_api_map() {
        let am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
        let result = am.map_free_call("abs", &[InferredType::Float]);
        assert!(result.is_some());
    }

    #[test]
    fn test_api_map_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<RustGdextApiMap>();
    }

    #[test]
    fn test_api_map_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<RustGdextApiMap>();
    }

    #[test]
    fn test_box_dyn_api_map_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<dyn ApiMap>>();
    }

    #[test]
    fn test_mock_api_map_usable_as_box_dyn_api_map() {
        let am: Box<dyn ApiMap> = Box::new(MockApiMap::always_some("result"));
        let result = am.map_free_call("anything", &[]);
        assert!(result.is_some());
    }

    #[test]
    fn test_box_dyn_api_map_method_call_works() {
        let am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
        let result = am.map_method_call(
            &InferredType::Class("Input".into()),
            "is_action_pressed",
            &[InferredType::GdString],
        );
        assert!(result.is_some());
    }
}
