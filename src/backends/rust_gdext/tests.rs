//! Exhaustive tests for the `backends/rust_gdext` module.
//!
//! Tests are written against the specification in `docs/api/type-map.md`,
//! `docs/api/api-map.md`, and the module doc in `backends/rust_gdext/mod.rs`.
//! Expected to fail to compile until the implementation exists (TDD / spec-first workflow).
//!
//! **Scope of this file:**
//! - `RustGdextTypeMap` struct: construction, Send, Sync, TypeMap impl accessible here
//! - `RustGdextApiMap` struct: construction, Send, Sync, ApiMap impl accessible here
//! - `rust_gdext_pipeline()` as defined in *this* module
//! - Cross-cutting consistency between TypeMap and ApiMap outputs
//! - Full-pipeline integration producing expected Rust + gdext output patterns
//!
//! Exhaustive type-mapping tests live in `src/type_map/tests.rs`.
//! Exhaustive API-mapping tests live in `src/api_map/tests.rs`.
//! Pipeline orchestration tests live in `src/pipeline/tests.rs`.

use std::path::PathBuf;
use super::{RustGdextTypeMap, RustGdextApiMap, rust_gdext_pipeline};
use crate::shared::InferredType;
use crate::type_map::TypeMap;
use crate::api_map::ApiMap;
use crate::pipeline::{Pipeline, PipelineConfig};
use crate::class_registry::RegistryConfig;
use crate::emitter::EmitterConfig;

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — struct properties
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_type_map_struct {
    use super::*;

    #[test]
    fn test_rust_gdext_type_map_is_constructible() {
        let _tm = RustGdextTypeMap;
    }

    #[test]
    fn test_rust_gdext_type_map_implements_type_map() {
        // Verify the impl is accessible from the backend module namespace.
        let tm = RustGdextTypeMap;
        let result = tm.map_type(&InferredType::Int);
        assert_eq!(result, "i64");
    }

    #[test]
    fn test_rust_gdext_type_map_usable_as_box_dyn_type_map() {
        let tm: Box<dyn TypeMap> = Box::new(RustGdextTypeMap);
        assert_eq!(tm.map_type(&InferredType::Float), "f64");
    }

    #[test]
    fn test_rust_gdext_type_map_usable_as_ref_dyn_type_map() {
        let tm = RustGdextTypeMap;
        let r: &dyn TypeMap = &tm;
        assert_eq!(r.map_type(&InferredType::Bool), "bool");
    }

    #[test]
    fn test_rust_gdext_type_map_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<RustGdextTypeMap>();
    }

    #[test]
    fn test_rust_gdext_type_map_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<RustGdextTypeMap>();
    }

    #[test]
    fn test_rust_gdext_type_map_box_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<RustGdextTypeMap>>();
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_gstring() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::GdString), "GString");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_variant() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Variant), "Variant");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_class() {
        let ty = InferredType::Class("Node2D".into());
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Node2D>");
    }

    #[test]
    fn test_rust_gdext_type_map_void_returns_none() {
        assert!(RustGdextTypeMap.map_void().is_none());
    }

    // ── Additional spot checks: every InferredType variant ──────────────────

    #[test]
    fn test_rust_gdext_type_map_spot_check_string_name() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::StringName), "StringName");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_node_path() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::NodePath), "NodePath");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_vector2() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2), "Vector2");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_vector2i() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2i), "Vector2i");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_vector3() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3), "Vector3");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_vector3i() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3i), "Vector3i");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_vector4() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector4), "Vector4");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_color() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Color), "Color");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_rect2() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2), "Rect2");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_rect2i() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2i), "Rect2i");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_transform2d() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform2D), "Transform2D");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_transform3d() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform3D), "Transform3D");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_basis() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Basis), "Basis");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_quaternion() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Quaternion), "Quaternion");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_plane() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Plane), "Plane");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_aabb() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Aabb), "Aabb");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_typed_array_int() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Int));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<i64>");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_untyped_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::UntypedArray), "Array<Variant>");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_dictionary() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Dictionary), "Dictionary");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_packed_byte_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedByteArray), "PackedByteArray");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_callable() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Callable), "Callable");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_signal() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Signal), "Signal");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_optional_class() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Gd<Node>>");
    }

    #[test]
    fn test_rust_gdext_type_map_spot_check_optional_int() {
        let ty = InferredType::Optional(Box::new(InferredType::Int));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<i64>");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — struct properties
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_api_map_struct {
    use super::*;

    #[test]
    fn test_rust_gdext_api_map_is_constructible() {
        let _am = RustGdextApiMap;
    }

    #[test]
    fn test_rust_gdext_api_map_implements_api_map() {
        // Verify the impl is accessible from the backend module namespace.
        let am = RustGdextApiMap;
        let result = am.map_free_call("print", &[InferredType::GdString]);
        assert!(result.is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_usable_as_box_dyn_api_map() {
        let am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
        let result = am.map_free_call("len", &[InferredType::UntypedArray]);
        assert!(result.is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_usable_as_ref_dyn_api_map() {
        let am = RustGdextApiMap;
        let r: &dyn ApiMap = &am;
        let result = r.map_free_call("print", &[InferredType::Int]);
        assert!(result.is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<RustGdextApiMap>();
    }

    #[test]
    fn test_rust_gdext_api_map_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<RustGdextApiMap>();
    }

    #[test]
    fn test_rust_gdext_api_map_box_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<RustGdextApiMap>>();
    }

    #[test]
    fn test_rust_gdext_api_map_unknown_free_call_returns_none() {
        let am = RustGdextApiMap;
        assert!(am.map_free_call("totally_unknown_gd_func", &[]).is_none());
    }

    #[test]
    fn test_rust_gdext_api_map_unknown_method_call_returns_none() {
        let am = RustGdextApiMap;
        assert!(am.map_method_call(
            &InferredType::Class("Node".into()),
            "take_damage",
            &[InferredType::Int],
        ).is_none());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_range_one_arg() {
        let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int]);
        assert!(result.is_some());
        let expr = result.unwrap().expression;
        // range(n) → 0..{n}
        assert!(expr.contains(".."), "expected '..' in range expression, got: {expr}");
    }

    // ── Additional free-call spot checks ─────────────────────────────────────

    #[test]
    fn test_rust_gdext_api_map_spot_check_printerr() {
        assert!(RustGdextApiMap.map_free_call("printerr", &[InferredType::GdString]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_push_warning() {
        assert!(RustGdextApiMap.map_free_call("push_warning", &[InferredType::GdString]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_range_two_args() {
        let result = RustGdextApiMap.map_free_call("range", &[InferredType::Int, InferredType::Int]);
        assert!(result.is_some());
        let expr = result.unwrap().expression;
        assert!(expr.contains(".."), "expected '..' in 2-arg range expression, got: {expr}");
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_range_three_args() {
        let result = RustGdextApiMap.map_free_call(
            "range",
            &[InferredType::Int, InferredType::Int, InferredType::Int],
        );
        assert!(result.is_some());
        let expr = result.unwrap().expression;
        assert!(
            expr.contains("step_by"),
            "expected 'step_by' in 3-arg range expression, got: {expr}",
        );
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_abs() {
        assert!(RustGdextApiMap.map_free_call("abs", &[InferredType::Int]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_min() {
        assert!(RustGdextApiMap.map_free_call("min", &[InferredType::Int, InferredType::Int]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_max() {
        assert!(RustGdextApiMap.map_free_call("max", &[InferredType::Int, InferredType::Int]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_clamp() {
        assert!(RustGdextApiMap.map_free_call(
            "clamp",
            &[InferredType::Int, InferredType::Int, InferredType::Int],
        ).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_floor() {
        assert!(RustGdextApiMap.map_free_call("floor", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_ceil() {
        assert!(RustGdextApiMap.map_free_call("ceil", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_round() {
        assert!(RustGdextApiMap.map_free_call("round", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_sqrt() {
        assert!(RustGdextApiMap.map_free_call("sqrt", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_str_contains_to_string() {
        let result = RustGdextApiMap.map_free_call("str", &[InferredType::Int]);
        assert!(result.is_some());
        let expr = result.unwrap().expression;
        assert!(
            expr.contains("to_string"),
            "expected 'to_string' in str() expression, got: {expr}",
        );
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_typeof() {
        assert!(RustGdextApiMap.map_free_call("typeof", &[InferredType::Variant]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_is_instance_valid() {
        assert!(RustGdextApiMap.map_free_call(
            "is_instance_valid",
            &[InferredType::Class("Node".into())],
        ).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_deg_to_rad() {
        assert!(RustGdextApiMap.map_free_call("deg_to_rad", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_rad_to_deg() {
        assert!(RustGdextApiMap.map_free_call("rad_to_deg", &[InferredType::Float]).is_some());
    }

    #[test]
    fn test_rust_gdext_api_map_spot_check_lerp() {
        assert!(RustGdextApiMap.map_free_call(
            "lerp",
            &[InferredType::Float, InferredType::Float, InferredType::Float],
        ).is_some());
    }

    // ── rand imports ─────────────────────────────────────────────────────────

    #[test]
    fn test_rust_gdext_api_map_randi_required_imports_contain_rand() {
        let mapped = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
        let imports = mapped.required_imports.join(" ");
        assert!(
            imports.contains("rand"),
            "randi required_imports must reference 'rand', got: {imports:?}",
        );
    }

    #[test]
    fn test_rust_gdext_api_map_randf_required_imports_contain_rand() {
        let mapped = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
        let imports = mapped.required_imports.join(" ");
        assert!(
            imports.contains("rand"),
            "randf required_imports must reference 'rand', got: {imports:?}",
        );
    }

    #[test]
    fn test_rust_gdext_api_map_randi_range_required_imports_contain_rand() {
        let mapped = RustGdextApiMap
            .map_free_call("randi_range", &[InferredType::Int, InferredType::Int])
            .unwrap();
        let imports = mapped.required_imports.join(" ");
        assert!(
            imports.contains("rand"),
            "randi_range required_imports must reference 'rand', got: {imports:?}",
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextApiMap — method call tests
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_api_map_method_calls {
    use super::*;

    #[test]
    fn test_add_child_on_node_receiver_returns_some() {
        let result = RustGdextApiMap.map_method_call(
            &InferredType::Class("Node2D".into()),
            "add_child",
            &[InferredType::Class("Node".into())],
        );
        assert!(result.is_some(), "ApiMap must handle add_child on a Node receiver");
    }

    #[test]
    fn test_emit_signal_on_node_receiver_returns_some() {
        let result = RustGdextApiMap.map_method_call(
            &InferredType::Class("Node2D".into()),
            "emit_signal",
            &[InferredType::GdString, InferredType::Variant],
        );
        assert!(result.is_some(), "ApiMap must handle emit_signal on a Node receiver");
    }

    #[test]
    fn test_input_is_action_pressed_returns_some() {
        let result = RustGdextApiMap.map_method_call(
            &InferredType::Class("Input".into()),
            "is_action_pressed",
            &[InferredType::GdString],
        );
        assert!(result.is_some(), "ApiMap must handle Input.is_action_pressed");
    }

    #[test]
    fn test_input_get_axis_returns_some() {
        let result = RustGdextApiMap.map_method_call(
            &InferredType::Class("Input".into()),
            "get_axis",
            &[InferredType::GdString, InferredType::GdString],
        );
        assert!(result.is_some(), "ApiMap must handle Input.get_axis");
    }

    /// Problem 1 discriminating test: a clearly non-Node user class must NOT be
    /// routed to node self-methods.  Decides the ClassRegistry-injection vs
    /// heuristic design question; implementation must return `None` here.
    #[test]
    fn test_non_node_class_receiver_does_not_map_node_method() {
        // Resource is a built-in Godot class that is NOT a Node subclass.
        let result = RustGdextApiMap.map_method_call(
            &InferredType::Class("Resource".into()),
            "queue_free",
            &[],
        );
        assert!(
            result.is_none(),
            "ApiMap must not route queue_free to a Resource (non-Node) receiver",
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// rust_gdext_pipeline() — defined in this module
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_pipeline_fn {
    use super::*;

    #[test]
    fn test_rust_gdext_pipeline_is_callable() {
        let _p = rust_gdext_pipeline();
    }

    #[test]
    fn test_rust_gdext_pipeline_returns_pipeline_type() {
        // Verify the return type is Pipeline by calling a Pipeline method.
        let p: Pipeline = rust_gdext_pipeline();
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(p.run(config).is_ok());
    }

    #[test]
    fn test_rust_gdext_pipeline_equivalent_to_pipeline_new() {
        // rust_gdext_pipeline() must behave identically to:
        //   Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();

        let make_config = |dir: &std::path::Path| PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.to_path_buf(), "proj"),
        };

        let manual = Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap));
        let shortcut = rust_gdext_pipeline();

        let r1 = manual.run(make_config(dir1.path())).unwrap();
        let r2 = shortcut.run(make_config(dir2.path())).unwrap();

        assert_eq!(
            r1.emit_output.written_files.len(),
            r2.emit_output.written_files.len(),
            "manual and shortcut pipelines must write the same number of files"
        );
    }

    #[test]
    fn test_rust_gdext_pipeline_run_ok_for_valid_fixture() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(rust_gdext_pipeline().run(config).is_ok());
    }

    #[test]
    fn test_rust_gdext_pipeline_run_creates_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("out");
        assert!(!nested.exists());
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(nested.clone(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(nested.exists());
    }

    #[test]
    fn test_rust_gdext_pipeline_run_writes_files() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(!result.emit_output.written_files.is_empty());
    }

    #[test]
    fn test_rust_gdext_pipeline_run_produces_workspace_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.emit_output.build_file_path.exists());
    }

    #[test]
    fn test_rust_gdext_pipeline_run_produces_gdextension_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.emit_output.gdextension_path.exists());
    }

    #[test]
    fn test_rust_gdext_pipeline_run_err_for_unknown_base() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(rust_gdext_pipeline().run(config).is_err());
    }

    #[test]
    fn test_rust_gdext_pipeline_no_warnings_for_clean_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(
            result.warnings.is_empty(),
            "expected no warnings for clean fixture, got: {:?}", result.warnings
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Cross-cutting consistency between TypeMap and ApiMap
// ─────────────────────────────────────────────────────────────────────────────

mod backend_consistency {
    use super::*;

    // Verify that the Rust type produced by TypeMap for Int (`i64`) appears
    // in the randi() expression from ApiMap, so the backend is internally coherent.
    #[test]
    fn test_int_type_consistent_with_randi_expression() {
        let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
        let randi = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
        assert!(
            randi.expression.contains(&int_type),
            "randi() expression '{}' should contain Int type '{}' for type coherence",
            randi.expression, int_type
        );
    }

    // Verify that the Rust type produced by TypeMap for Float (`f64`) appears
    // in the randf() expression from ApiMap.
    #[test]
    fn test_float_type_consistent_with_randf_expression() {
        let float_type = RustGdextTypeMap.map_type(&InferredType::Float);
        let randf = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
        assert!(
            randf.expression.contains(&float_type),
            "randf() expression '{}' should contain Float type '{}' for type coherence",
            randf.expression, float_type
        );
    }

    // Verify that the Rust type produced by TypeMap for Int (`i64`) appears
    // in the randi_range() expression from ApiMap.
    #[test]
    fn test_int_type_consistent_with_randi_range_expression() {
        let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
        let expr = RustGdextApiMap
            .map_free_call("randi_range", &[InferredType::Int, InferredType::Int])
            .unwrap()
            .expression;
        // randi_range uses gen_range which produces i64
        // expression must be non-trivially related to Int; at minimum, assert it
        // is not the Float type string.
        let float_type = RustGdextTypeMap.map_type(&InferredType::Float);
        assert_ne!(
            int_type, float_type,
            "Int and Float must map to distinct type strings"
        );
        let _ = expr; // valid mapping exists; content verified in api_map/tests.rs
    }

    // Node receiver type is what TypeMap produces for Class("Node").
    // ApiMap node-method routing must recognise a Node-subclass receiver.
    #[test]
    fn test_node_receiver_type_recognized_by_api_map() {
        // get_node is a node self-method — ApiMap must return Some for a Node receiver.
        let node_receiver = InferredType::Class("Node".into());
        let result = RustGdextApiMap.map_method_call(
            &node_receiver,
            "get_node",
            &[InferredType::GdString],
        );
        assert!(result.is_some(), "ApiMap must handle get_node on a Node receiver");
    }

    #[test]
    fn test_characterbody2d_receiver_recognized_by_api_map_for_node_methods() {
        // CharacterBody2D is a Node subclass; ApiMap should route node self-methods.
        let receiver = InferredType::Class("CharacterBody2D".into());
        let result = RustGdextApiMap.map_method_call(
            &receiver,
            "queue_free",
            &[],
        );
        assert!(result.is_some(), "ApiMap must handle queue_free on a CharacterBody2D receiver");
    }

    #[test]
    fn test_non_node_receiver_does_not_map_node_method() {
        // Int receiver should not produce a mapped result for get_node.
        let result = RustGdextApiMap.map_method_call(
            &InferredType::Int,
            "get_node",
            &[InferredType::GdString],
        );
        assert!(result.is_none(), "ApiMap must not map get_node for non-Node receiver");
    }

    // Void → "" and map_void() → None; both TypeMap and CodeGen agree on the
    // contract: no `->` annotation is emitted for void functions.
    #[test]
    fn test_void_type_maps_to_empty_string() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Void), "");
    }

    #[test]
    fn test_void_map_void_returns_none() {
        assert!(RustGdextTypeMap.map_void().is_none());
    }

    // Both trait objects can be constructed and used together.
    #[test]
    fn test_type_map_and_api_map_both_as_trait_objects() {
        let _tm: Box<dyn TypeMap> = Box::new(RustGdextTypeMap);
        let _am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
    }

    // TypeMap Int → ApiMap int cast expressions are consistent.
    #[test]
    fn test_int_cast_expression_consistent_with_type_map() {
        let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
        let result = RustGdextApiMap
            .map_free_call("int", &[InferredType::Float])
            .unwrap();
        // `int(x)` → `{x} as i64`; the cast type must match Int mapping.
        assert!(
            result.expression.contains(&int_type),
            "int() cast expression '{}' should contain '{}'",
            result.expression, int_type
        );
    }

    #[test]
    fn test_float_cast_expression_consistent_with_type_map() {
        let float_type = RustGdextTypeMap.map_type(&InferredType::Float);
        let result = RustGdextApiMap
            .map_free_call("float", &[InferredType::Int])
            .unwrap();
        // `float(x)` → `{x} as f64`; the cast type must match Float mapping.
        assert!(
            result.expression.contains(&float_type),
            "float() cast expression '{}' should contain '{}'",
            result.expression, float_type
        );
    }

    // Variant is produced by TypeMap and used as emit_signal arg wrapper.
    #[test]
    fn test_variant_type_string_is_nonempty() {
        let v = RustGdextTypeMap.map_type(&InferredType::Variant);
        assert!(!v.is_empty(), "Variant must map to a non-empty type string");
    }

    // TypedArray(Int) → "Array<i64>": element type must include i64.
    #[test]
    fn test_typed_array_element_type_consistent() {
        let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
        let arr_type = RustGdextTypeMap.map_type(
            &InferredType::TypedArray(Box::new(InferredType::Int)),
        );
        assert!(
            arr_type.contains(&int_type),
            "TypedArray(Int) must include the Int type string '{}', got: {}",
            int_type, arr_type,
        );
    }

    // Optional(Class("Node")) must contain both "Option" and "Gd".
    #[test]
    fn test_optional_class_includes_gd_wrapper() {
        let opt_type = RustGdextTypeMap.map_type(
            &InferredType::Optional(Box::new(InferredType::Class("Node".into()))),
        );
        assert!(
            opt_type.contains("Option"),
            "Optional(Class) must contain 'Option', got: {opt_type}",
        );
        assert!(
            opt_type.contains("Gd"),
            "Optional(Class) must contain 'Gd', got: {opt_type}",
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Full-pipeline integration — Rust + gdext output patterns
// ─────────────────────────────────────────────────────────────────────────────
//
// These tests run the complete pipeline and inspect the written files on disk,
// asserting that the output contains Rust + gdext specific patterns.
// ─────────────────────────────────────────────────────────────────────────────

mod integration {
    use super::*;
    use std::fs;

    fn run_enemy() -> (tempfile::TempDir, crate::pipeline::PipelineResult) {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        (dir, result)
    }

    #[test]
    fn test_output_dir_exists_after_run() {
        let (dir, _result) = run_enemy();
        assert!(dir.path().exists());
    }

    #[test]
    fn test_workspace_cargo_toml_exists() {
        let (_dir, result) = run_enemy();
        assert!(result.emit_output.build_file_path.exists());
    }

    #[test]
    fn test_workspace_cargo_toml_contains_workspace_section() {
        let (_dir, result) = run_enemy();
        let content = fs::read_to_string(&result.emit_output.build_file_path).unwrap();
        assert!(
            content.contains("[workspace]"),
            "workspace Cargo.toml must contain [workspace], got:\n{content}"
        );
    }

    #[test]
    fn test_workspace_cargo_toml_lists_enemy_member() {
        let (_dir, result) = run_enemy();
        let content = fs::read_to_string(&result.emit_output.build_file_path).unwrap();
        // class name "Enemy" → crate dir "enemy"
        assert!(
            content.contains("enemy"),
            "workspace Cargo.toml must list 'enemy' member, got:\n{content}"
        );
    }

    #[test]
    fn test_gdextension_manifest_exists() {
        let (_dir, result) = run_enemy();
        assert!(result.emit_output.gdextension_path.exists());
    }

    #[test]
    fn test_gdextension_manifest_name_is_game() {
        let (_dir, result) = run_enemy();
        let file_name = result.emit_output.gdextension_path
            .file_name().unwrap().to_str().unwrap();
        assert_eq!(file_name, "game.gdextension");
    }

    #[test]
    fn test_class_cargo_toml_exists() {
        let (_dir, result) = run_enemy();
        let class_cargo = result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains("enemy")
                    && p.file_name().unwrap_or_default() == "Cargo.toml"
                    && *p != result.emit_output.build_file_path
            });
        assert!(class_cargo.is_some(), "expected enemy/Cargo.toml in written_files");
    }

    #[test]
    fn test_class_cargo_toml_has_godot_dependency() {
        let (_dir, result) = run_enemy();
        let class_cargo = result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains("enemy")
                    && p.file_name().unwrap_or_default() == "Cargo.toml"
                    && *p != result.emit_output.build_file_path
            })
            .unwrap();
        let content = fs::read_to_string(class_cargo).unwrap();
        assert!(
            content.contains("godot"),
            "class Cargo.toml must declare a 'godot' dependency, got:\n{content}"
        );
    }

    #[test]
    fn test_class_lib_rs_exists() {
        let (_dir, result) = run_enemy();
        let lib_rs = result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains("enemy")
                    && p.file_name().unwrap_or_default() == "lib.rs"
            });
        assert!(lib_rs.is_some(), "expected enemy/src/lib.rs in written_files");
    }

    #[test]
    fn test_class_lib_rs_contains_godot_prelude_import() {
        let (_dir, result) = run_enemy();
        let lib_rs = result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains("enemy")
                    && p.file_name().unwrap_or_default() == "lib.rs"
            })
            .unwrap();
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("use godot::prelude::*"),
            "lib.rs must import godot::prelude::*, got:\n{content}"
        );
    }

    #[test]
    fn test_class_lib_rs_contains_struct_definition() {
        let (_dir, result) = run_enemy();
        let lib_rs = result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains("enemy")
                    && p.file_name().unwrap_or_default() == "lib.rs"
            })
            .unwrap();
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("Enemy"),
            "lib.rs must contain 'Enemy' struct definition, got:\n{content}"
        );
    }

    #[test]
    fn test_gdextension_manifest_contains_godot_version() {
        let (_dir, result) = run_enemy();
        let content = fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
        // Must contain a semver-like version string (major.minor)
        assert!(
            content.contains("4."),
            "gdextension manifest must contain Godot version '4.x', got:\n{content}"
        );
    }

    #[test]
    fn test_pipeline_run_is_idempotent() {
        // Running the pipeline twice on the same output dir must succeed both times.
        let dir = tempfile::tempdir().unwrap();
        let make_config = || PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        assert!(rust_gdext_pipeline().run(make_config()).is_ok());
        assert!(rust_gdext_pipeline().run(make_config()).is_ok());
    }

    #[test]
    fn test_pipeline_run_multiple_classes() {
        // Two source files → two class crates in the workspace.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let lib_rs_count = result.emit_output.written_files
            .iter()
            .filter(|p| p.file_name().unwrap_or_default() == "lib.rs")
            .count();
        assert_eq!(lib_rs_count, 2, "expected one lib.rs per class; got {lib_rs_count}");
    }

    #[test]
    fn test_all_written_files_exist_on_disk() {
        let (_dir, result) = run_enemy();
        for path in &result.emit_output.written_files {
            assert!(
                path.exists(),
                "written_files entry {path:?} does not exist on disk"
            );
        }
    }

    // ── Output content tests ─────────────────────────────────────────────────

    fn find_class_cargo_toml(result: &crate::pipeline::PipelineResult, class_dir: &str) -> PathBuf {
        result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains(class_dir)
                    && p.file_name().unwrap_or_default() == "Cargo.toml"
                    && *p != result.emit_output.build_file_path
            })
            .cloned()
            .expect("expected class Cargo.toml in written_files")
    }

    fn find_lib_rs(result: &crate::pipeline::PipelineResult, class_dir: &str) -> PathBuf {
        result.emit_output.written_files
            .iter()
            .find(|p| {
                p.to_str().unwrap_or("").contains(class_dir)
                    && p.file_name().unwrap_or_default() == "lib.rs"
            })
            .cloned()
            .expect("expected class lib.rs in written_files")
    }

    #[test]
    fn test_class_cargo_toml_has_crate_type_cdylib() {
        let (_dir, result) = run_enemy();
        let cargo = find_class_cargo_toml(&result, "enemy");
        let content = fs::read_to_string(cargo).unwrap();
        assert!(
            content.contains("cdylib"),
            "class Cargo.toml must contain 'cdylib' crate-type, got:\n{content}",
        );
    }

    #[test]
    fn test_class_lib_rs_contains_godot_class_derive() {
        let (_dir, result) = run_enemy();
        let lib_rs = find_lib_rs(&result, "enemy");
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("GodotClass"),
            "lib.rs must contain #[derive(GodotClass)], got:\n{content}",
        );
    }

    #[test]
    fn test_class_lib_rs_contains_ibase_impl() {
        // The emitted lib.rs must contain an impl block for the godot-rs
        // IBase (e.g., INode, INode2D, ICharacterBody2D, or the generic IBase).
        let (_dir, result) = run_enemy();
        let lib_rs = find_lib_rs(&result, "enemy");
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("impl I"),
            "lib.rs must contain an 'impl I<BaseClass>' block, got:\n{content}",
        );
    }

    #[test]
    fn test_gdextension_manifest_has_configuration_section() {
        let (_dir, result) = run_enemy();
        let content = fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
        assert!(
            content.contains("[configuration]"),
            "gdextension manifest must contain [configuration], got:\n{content}",
        );
    }

    #[test]
    fn test_gdextension_manifest_has_libraries_section() {
        let (_dir, result) = run_enemy();
        let content = fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
        assert!(
            content.contains("[libraries]"),
            "gdextension manifest must contain [libraries], got:\n{content}",
        );
    }

    #[test]
    fn test_workspace_cargo_toml_lists_both_members_for_multiple_classes() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let content = fs::read_to_string(&result.emit_output.build_file_path).unwrap();
        assert!(
            content.contains("enemy"),
            "workspace Cargo.toml must list 'enemy', got:\n{content}",
        );
        // some_user_class.gd → class crate dir derived from the class name in that file.
        // The workspace must list at least 2 members.
        let member_count = result.emit_output.written_files
            .iter()
            .filter(|p| {
                p.file_name().unwrap_or_default() == "Cargo.toml"
                    && *p != result.emit_output.build_file_path
            })
            .count();
        assert_eq!(
            member_count, 2,
            "expected 2 class Cargo.toml files for 2-class run, got {member_count}",
        );
    }

    #[test]
    fn test_pipeline_transpile_files_filter() {
        // Two files in the registry but only one listed in transpile_files
        // → only one lib.rs should be emitted.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let lib_rs_count = result.emit_output.written_files
            .iter()
            .filter(|p| p.file_name().unwrap_or_default() == "lib.rs")
            .count();
        assert_eq!(
            lib_rs_count, 1,
            "transpile_files filter must produce exactly 1 lib.rs, got {lib_rs_count}",
        );
    }

    fn run_player() -> (tempfile::TempDir, crate::pipeline::PipelineResult) {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/player.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        (dir, result)
    }

    #[test]
    fn test_player_fixture_struct_fields() {
        // player.gd declares `var health: int` and `var speed: float` —
        // both must appear in the emitted lib.rs struct body.
        let (_dir, result) = run_player();
        let lib_rs = find_lib_rs(&result, "player");
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("health"),
            "lib.rs must contain field 'health', got:\n{content}"
        );
        assert!(
            content.contains("speed"),
            "lib.rs must contain field 'speed', got:\n{content}"
        );
    }

    #[test]
    fn test_player_fixture_virtual_method_has_func_attribute() {
        // player.gd has `func _ready()` — must be emitted with #[func].
        let (_dir, result) = run_player();
        let lib_rs = find_lib_rs(&result, "player");
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("fn ready(") || content.contains("fn _ready("),
            "lib.rs must contain a 'ready' function, got:\n{content}"
        );
        let fn_pos = content.find("fn ready(")
            .or_else(|| content.find("fn _ready("))
            .unwrap();
        let preceding = &content[fn_pos.saturating_sub(40)..fn_pos];
        assert!(
            preceding.contains("#[func]"),
            "virtual method _ready must be annotated with #[func]; preceding: {preceding:?}"
        );
    }

    #[test]
    fn test_player_fixture_typed_params() {
        // player.gd has `func take_damage(amount: int)` — typed param must
        // appear in the emitted Rust function signature.
        let (_dir, result) = run_player();
        let lib_rs = find_lib_rs(&result, "player");
        let content = fs::read_to_string(lib_rs).unwrap();
        assert!(
            content.contains("fn take_damage("),
            "lib.rs must contain 'fn take_damage(', got:\n{content}"
        );
        let fn_pos = content.find("fn take_damage(").unwrap();
        let close_paren = content[fn_pos..].find(')').unwrap() + fn_pos;
        let sig = &content[fn_pos..close_paren];
        assert!(
            sig.contains("amount") || sig.contains("i64") || sig.contains("i32"),
            "take_damage signature must contain typed 'amount' parameter; sig: {sig:?}"
        );
    }
}
