//! Exhaustive unit tests for the `type_map` module.
//!
//! Tests are written against the specification in `docs/api/type-map.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use super::TypeMap;
use crate::shared::InferredType;
use crate::backends::rust_gdext::RustGdextTypeMap;

// ─────────────────────────────────────────────────────────────────────────────
// Mock TypeMap — verifies trait default method delegation
// ─────────────────────────────────────────────────────────────────────────────

/// A minimal mock that records the *last* InferredType passed to map_type.
/// Used to verify that the default trait methods delegate correctly.
struct MockTypeMap {
    /// If set, map_type returns this string regardless of the input type.
    fixed_output: String,
}

impl MockTypeMap {
    fn fixed(output: &str) -> Self {
        Self { fixed_output: output.to_string() }
    }
}

impl TypeMap for MockTypeMap {
    fn map_type(&self, _ty: &InferredType) -> String {
        self.fixed_output.clone()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Trait default method delegation
// ─────────────────────────────────────────────────────────────────────────────

mod trait_defaults {
    use super::*;

    #[test]
    fn test_map_class_delegates_to_map_type() {
        // map_class must call map_type with InferredType::Class(name)
        let tm = MockTypeMap::fixed("Gd<Node>");
        assert_eq!(tm.map_class("Node"), "Gd<Node>");
    }

    #[test]
    fn test_map_optional_delegates_to_map_type() {
        let tm = MockTypeMap::fixed("Option<i64>");
        assert_eq!(
            tm.map_optional(&InferredType::Int),
            "Option<i64>"
        );
    }

    #[test]
    fn test_map_variant_delegates_to_map_type() {
        let tm = MockTypeMap::fixed("Variant");
        assert_eq!(tm.map_variant(), "Variant");
    }

    #[test]
    fn test_map_typed_array_delegates_to_map_type() {
        let tm = MockTypeMap::fixed("Array<i64>");
        assert_eq!(tm.map_typed_array(&InferredType::Int), "Array<i64>");
    }

    #[test]
    fn test_map_void_returns_none_when_map_type_returns_empty_string() {
        // Default map_void: if map_type(&Void) == "" => return None
        let tm = MockTypeMap::fixed("");
        assert_eq!(tm.map_void(), None);
    }

    #[test]
    fn test_map_void_returns_some_when_map_type_returns_nonempty() {
        // Default map_void: if map_type(&Void) == "void" => return Some("void")
        // (e.g. a C# backend mock)
        let tm = MockTypeMap::fixed("void");
        assert_eq!(tm.map_void(), Some("void".to_string()));
    }

    #[test]
    fn test_map_void_some_string_matches_map_type_output() {
        let tm = MockTypeMap::fixed("unit");
        assert_eq!(tm.map_void(), Some("unit".to_string()));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — primitive types
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_primitives {
    use super::*;

    #[test]
    fn test_int_maps_to_i64() {
        let tm = RustGdextTypeMap;
        assert_eq!(tm.map_type(&InferredType::Int), "i64");
    }

    #[test]
    fn test_float_maps_to_f64() {
        let tm = RustGdextTypeMap;
        assert_eq!(tm.map_type(&InferredType::Float), "f64");
    }

    #[test]
    fn test_bool_maps_to_bool() {
        let tm = RustGdextTypeMap;
        assert_eq!(tm.map_type(&InferredType::Bool), "bool");
    }

    #[test]
    fn test_gdstring_maps_to_gstring() {
        let tm = RustGdextTypeMap;
        assert_eq!(tm.map_type(&InferredType::GdString), "GString");
    }

    #[test]
    fn test_stringname_maps_to_stringname() {
        let tm = RustGdextTypeMap;
        assert_eq!(tm.map_type(&InferredType::StringName), "StringName");
    }

    #[test]
    fn test_nodepath_maps_to_nodepath() {
        let tm = RustGdextTypeMap;
        assert_eq!(tm.map_type(&InferredType::NodePath), "NodePath");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — math / geometry types
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_math_types {
    use super::*;

    #[test]
    fn test_vector2_maps_to_vector2() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2), "Vector2");
    }

    #[test]
    fn test_vector2i_maps_to_vector2i() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector2i), "Vector2i");
    }

    #[test]
    fn test_vector3_maps_to_vector3() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3), "Vector3");
    }

    #[test]
    fn test_vector3i_maps_to_vector3i() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector3i), "Vector3i");
    }

    #[test]
    fn test_vector4_maps_to_vector4() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Vector4), "Vector4");
    }

    #[test]
    fn test_color_maps_to_color() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Color), "Color");
    }

    #[test]
    fn test_rect2_maps_to_rect2() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2), "Rect2");
    }

    #[test]
    fn test_rect2i_maps_to_rect2i() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rect2i), "Rect2i");
    }

    #[test]
    fn test_transform2d_maps_to_transform2d() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform2D), "Transform2D");
    }

    #[test]
    fn test_transform3d_maps_to_transform3d() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Transform3D), "Transform3D");
    }

    #[test]
    fn test_basis_maps_to_basis() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Basis), "Basis");
    }

    #[test]
    fn test_quaternion_maps_to_quaternion() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Quaternion), "Quaternion");
    }

    #[test]
    fn test_plane_maps_to_plane() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Plane), "Plane");
    }

    #[test]
    fn test_aabb_maps_to_aabb() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Aabb), "Aabb");
    }

    // ── A. Projection (missing from original tests) ──────────────────────────
    #[test]
    fn test_projection_maps_to_projection() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Projection), "Projection");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — collection types
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_collections {
    use super::*;

    #[test]
    fn test_typed_array_int_maps_to_array_i64() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Int));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<i64>");
    }

    #[test]
    fn test_typed_array_float_maps_to_array_f64() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Float));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<f64>");
    }

    #[test]
    fn test_typed_array_bool_maps_to_array_bool() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Bool));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<bool>");
    }

    #[test]
    fn test_typed_array_gstring_maps_to_array_gstring() {
        let ty = InferredType::TypedArray(Box::new(InferredType::GdString));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<GString>");
    }

    #[test]
    fn test_typed_array_class_maps_to_array_gd() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Class("Node2D".into())));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<Gd<Node2D>>");
    }

    #[test]
    fn test_typed_array_variant_maps_to_array_variant() {
        let ty = InferredType::TypedArray(Box::new(InferredType::Variant));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<Variant>");
    }

    #[test]
    fn test_nested_typed_array_maps_correctly() {
        // Array<Array<i64>>
        let inner = InferredType::TypedArray(Box::new(InferredType::Int));
        let outer = InferredType::TypedArray(Box::new(inner));
        assert_eq!(RustGdextTypeMap.map_type(&outer), "Array<Array<i64>>");
    }

    #[test]
    fn test_untyped_array_maps_to_array_variant() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::UntypedArray), "Array<Variant>");
    }

    #[test]
    fn test_dictionary_maps_to_dictionary() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Dictionary), "Dictionary");
    }

    #[test]
    fn test_packed_byte_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedByteArray), "PackedByteArray");
    }

    #[test]
    fn test_packed_int32_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedInt32Array), "PackedInt32Array");
    }

    #[test]
    fn test_packed_int64_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedInt64Array), "PackedInt64Array");
    }

    #[test]
    fn test_packed_float32_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedFloat32Array), "PackedFloat32Array");
    }

    #[test]
    fn test_packed_float64_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedFloat64Array), "PackedFloat64Array");
    }

    #[test]
    fn test_packed_string_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedStringArray), "PackedStringArray");
    }

    #[test]
    fn test_packed_vector2_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedVector2Array), "PackedVector2Array");
    }

    #[test]
    fn test_packed_vector3_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedVector3Array), "PackedVector3Array");
    }

    #[test]
    fn test_packed_color_array() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::PackedColorArray), "PackedColorArray");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — object / class types
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_object_types {
    use super::*;

    #[test]
    fn test_class_node2d_maps_to_gd_node2d() {
        let ty = InferredType::Class("Node2D".into());
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Node2D>");
    }

    #[test]
    fn test_class_characterbody2d_maps_to_gd() {
        let ty = InferredType::Class("CharacterBody2D".into());
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<CharacterBody2D>");
    }

    #[test]
    fn test_class_label_maps_to_gd_label() {
        let ty = InferredType::Class("Label".into());
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Label>");
    }

    #[test]
    fn test_class_node_maps_to_gd_node() {
        let ty = InferredType::Class("Node".into());
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Gd<Node>");
    }

    #[test]
    fn test_optional_class_node2d_maps_to_option_gd() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Node2D".into())));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Gd<Node2D>>");
    }

    #[test]
    fn test_optional_class_label_maps_to_option_gd() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Label".into())));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Gd<Label>>");
    }

    #[test]
    fn test_optional_int_maps_to_option_i64() {
        let ty = InferredType::Optional(Box::new(InferredType::Int));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<i64>");
    }

    #[test]
    fn test_optional_gstring_maps_to_option_gstring() {
        let ty = InferredType::Optional(Box::new(InferredType::GdString));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<GString>");
    }

    #[test]
    fn test_optional_variant_maps_to_option_variant() {
        let ty = InferredType::Optional(Box::new(InferredType::Variant));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Option<Variant>");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — misc types (Callable, Signal, Variant, Void)
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_misc {
    use super::*;

    #[test]
    fn test_callable_maps_to_callable() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Callable), "Callable");
    }

    #[test]
    fn test_signal_maps_to_signal() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Signal), "Signal");
    }

    #[test]
    fn test_variant_maps_to_variant() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Variant), "Variant");
    }

    #[test]
    fn test_void_maps_to_empty_string() {
        // Void → "" from map_type; map_void() then converts "" → None
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Void), "");
    }

    // ── B. Rid (resource ID) ──────────────────────────────────────────────────
    #[test]
    fn test_rid_maps_to_rid() {
        assert_eq!(RustGdextTypeMap.map_type(&InferredType::Rid), "Rid");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — void / return annotation
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_void_annotation {
    use super::*;

    #[test]
    fn test_map_void_returns_none() {
        // Rust omits the return annotation entirely for void functions
        assert_eq!(RustGdextTypeMap.map_void(), None);
    }

    #[test]
    fn test_map_void_none_means_no_arrow_annotation() {
        // Contract: codegen checks map_void().is_none() to skip emitting `->`
        assert!(RustGdextTypeMap.map_void().is_none());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — convenience default methods
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_convenience_methods {
    use super::*;

    #[test]
    fn test_map_class_node2d() {
        assert_eq!(RustGdextTypeMap.map_class("Node2D"), "Gd<Node2D>");
    }

    #[test]
    fn test_map_class_characterbody2d() {
        assert_eq!(RustGdextTypeMap.map_class("CharacterBody2D"), "Gd<CharacterBody2D>");
    }

    #[test]
    fn test_map_class_matches_map_type_class() {
        let name = "Sprite2D";
        let via_method = RustGdextTypeMap.map_class(name);
        let via_type = RustGdextTypeMap.map_type(&InferredType::Class(name.into()));
        assert_eq!(via_method, via_type);
    }

    #[test]
    fn test_map_optional_class_label() {
        let inner = InferredType::Class("Label".into());
        assert_eq!(RustGdextTypeMap.map_optional(&inner), "Option<Gd<Label>>");
    }

    #[test]
    fn test_map_optional_int() {
        assert_eq!(RustGdextTypeMap.map_optional(&InferredType::Int), "Option<i64>");
    }

    #[test]
    fn test_map_optional_matches_map_type_optional() {
        let inner = InferredType::Float;
        let via_method = RustGdextTypeMap.map_optional(&inner);
        let via_type = RustGdextTypeMap.map_type(&InferredType::Optional(Box::new(inner)));
        assert_eq!(via_method, via_type);
    }

    #[test]
    fn test_map_variant_returns_variant() {
        assert_eq!(RustGdextTypeMap.map_variant(), "Variant");
    }

    #[test]
    fn test_map_variant_matches_map_type_variant() {
        let via_method = RustGdextTypeMap.map_variant();
        let via_type = RustGdextTypeMap.map_type(&InferredType::Variant);
        assert_eq!(via_method, via_type);
    }

    #[test]
    fn test_map_typed_array_int() {
        assert_eq!(RustGdextTypeMap.map_typed_array(&InferredType::Int), "Array<i64>");
    }

    #[test]
    fn test_map_typed_array_class() {
        let elem = InferredType::Class("Node".into());
        assert_eq!(RustGdextTypeMap.map_typed_array(&elem), "Array<Gd<Node>>");
    }

    #[test]
    fn test_map_typed_array_matches_map_type_typed_array() {
        let elem = InferredType::Bool;
        let via_method = RustGdextTypeMap.map_typed_array(&elem);
        let via_type = RustGdextTypeMap.map_type(&InferredType::TypedArray(Box::new(elem)));
        assert_eq!(via_method, via_type);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeMap as trait object (Send + Sync)
// ─────────────────────────────────────────────────────────────────────────────

mod trait_object_usage {
    use super::*;

    #[test]
    fn test_rust_gdext_type_map_usable_as_box_dyn_type_map() {
        let tm: Box<dyn TypeMap> = Box::new(RustGdextTypeMap);
        assert_eq!(tm.map_type(&InferredType::Int), "i64");
    }

    #[test]
    fn test_type_map_is_send() {
        fn assert_send<T: Send>() {}
        assert_send::<RustGdextTypeMap>();
    }

    #[test]
    fn test_type_map_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<RustGdextTypeMap>();
    }

    #[test]
    fn test_box_dyn_type_map_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<dyn TypeMap>>();
    }

    #[test]
    fn test_mock_type_map_usable_as_box_dyn_type_map() {
        let tm: Box<dyn TypeMap> = Box::new(MockTypeMap::fixed("i64"));
        assert_eq!(tm.map_type(&InferredType::Float), "i64");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RustGdextTypeMap — Enum and Bitfield types (C, D, E, F)
// ─────────────────────────────────────────────────────────────────────────────

mod rust_gdext_enum_bitfield {
    use super::*;

    // ── C. Enum — global (no class qualifier) ────────────────────────────────

    #[test]
    fn test_enum_global_error() {
        let ty = InferredType::Enum { class: None, name: "Error".into() };
        assert_eq!(RustGdextTypeMap.map_type(&ty), "godot::global::Error");
    }

    #[test]
    fn test_enum_global_side() {
        let ty = InferredType::Enum { class: None, name: "Side".into() };
        assert_eq!(RustGdextTypeMap.map_type(&ty), "godot::global::Side");
    }

    // ── D. Enum — class-scoped ────────────────────────────────────────────────

    #[test]
    fn test_enum_class_aes_context_mode() {
        // snake("AESContext") == "aes_context"  (leading all-caps acronym)
        let ty = InferredType::Enum { class: Some("AESContext".into()), name: "Mode".into() };
        assert_eq!(
            RustGdextTypeMap.map_type(&ty),
            "godot::classes::aes_context::Mode"
        );
    }

    #[test]
    fn test_enum_class_physics_server_2d_body_mode() {
        // snake("PhysicsServer2D") == "physics_server_2d"
        let ty = InferredType::Enum {
            class: Some("PhysicsServer2D".into()),
            name: "BodyMode".into(),
        };
        assert_eq!(
            RustGdextTypeMap.map_type(&ty),
            "godot::classes::physics_server_2d::BodyMode"
        );
    }

    #[test]
    fn test_enum_class_node_process_mode() {
        // snake("Node") == "node"
        let ty = InferredType::Enum {
            class: Some("Node".into()),
            name: "ProcessMode".into(),
        };
        assert_eq!(
            RustGdextTypeMap.map_type(&ty),
            "godot::classes::node::ProcessMode"
        );
    }

    // ── E. Bitfield — global ──────────────────────────────────────────────────

    #[test]
    fn test_bitfield_global_flow_direction() {
        let ty = InferredType::Bitfield { class: None, name: "FlowDirection".into() };
        assert_eq!(RustGdextTypeMap.map_type(&ty), "godot::global::FlowDirection");
    }

    // ── F. Bitfield — class-scoped ────────────────────────────────────────────

    #[test]
    fn test_bitfield_class_physics_server_2d_body_mode() {
        let ty = InferredType::Bitfield {
            class: Some("PhysicsServer2D".into()),
            name: "BodyMode".into(),
        };
        assert_eq!(
            RustGdextTypeMap.map_type(&ty),
            "godot::classes::physics_server_2d::BodyMode"
        );
    }

    #[test]
    fn test_bitfield_class_rendering_server_texture_flags() {
        // snake("RenderingServer") == "rendering_server"
        let ty = InferredType::Bitfield {
            class: Some("RenderingServer".into()),
            name: "TextureFlags".into(),
        };
        assert_eq!(
            RustGdextTypeMap.map_type(&ty),
            "godot::classes::rendering_server::TextureFlags"
        );
    }

    // ── H. TypedArray(Enum(...)) — recursive map_type through enum path ───────

    #[test]
    fn test_typed_array_of_global_enum() {
        // TypedArray(Enum { class: None, name: "Error" }) → "Array<godot::global::Error>"
        let ty = InferredType::TypedArray(Box::new(
            InferredType::Enum { class: None, name: "Error".into() },
        ));
        assert_eq!(RustGdextTypeMap.map_type(&ty), "Array<godot::global::Error>");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// to_snake_case conversion edge cases (G)
//
// Tests the UpperCamelCase → snake_case helper used by the Enum/Bitfield arms
// of RustGdextTypeMap::map_type. Verified indirectly via Enum paths so the
// helper can remain private to the backend while its contract is locked in here.
// ─────────────────────────────────────────────────────────────────────────────

mod snake_case_conversion {
    use super::*;

    /// Helper: call map_type with a class-scoped Enum and extract only the
    /// module segment (the snake_case class name) from the resulting path.
    /// e.g. "godot::classes::node_2d::X" → "node_2d"
    fn snake_segment(class: &str) -> String {
        let ty = InferredType::Enum {
            class: Some(class.into()),
            name: "X".into(),
        };
        let full = RustGdextTypeMap.map_type(&ty);
        // path is "godot::classes::<snake>::X"
        full.strip_prefix("godot::classes::")
            .and_then(|s| s.strip_suffix("::X"))
            .unwrap_or(&full)
            .to_string()
    }

    #[test]
    fn test_node() {
        assert_eq!(snake_segment("Node"), "node");
    }

    #[test]
    fn test_node_2d() {
        assert_eq!(snake_segment("Node2D"), "node_2d");
    }

    #[test]
    fn test_sprite_2d() {
        assert_eq!(snake_segment("Sprite2D"), "sprite_2d");
    }

    #[test]
    fn test_physics_server_2d() {
        assert_eq!(snake_segment("PhysicsServer2D"), "physics_server_2d");
    }

    #[test]
    fn test_aes_context_leading_acronym() {
        // Leading all-caps acronym: "AES" must not become "a_e_s_context"
        assert_eq!(snake_segment("AESContext"), "aes_context");
    }

    #[test]
    fn test_rendering_server() {
        assert_eq!(snake_segment("RenderingServer"), "rendering_server");
    }

    #[test]
    fn test_animation_node_blend_tree() {
        assert_eq!(snake_segment("AnimationNodeBlendTree"), "animation_node_blend_tree");
    }
}
