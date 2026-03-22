//! Exhaustive unit tests for the `api_map` module.
//!
//! Tests are written against the specification in `docs/api/api-map.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! Split into one file per submodule under `tests/`.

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

mod mapped_call;
mod mock_api_map;
mod free_print_family;
mod free_len;
mod free_range;
mod free_scalar_math;
mod free_trig;
mod free_angle_misc;
mod free_type_conversion;
mod free_random;
mod free_unknown;
mod method_node_self;
mod method_input_singleton;
mod method_unknown;
mod trait_object_usage;

// ── Phase 5 tests ─────────────────────────────────────────────────────────────
mod method_vector;
mod method_array;
mod method_dict;
mod method_string;
mod method_object;
mod method_singletons;

// ── Phase 9 tests ─────────────────────────────────────────────────────────────
mod method_packed_array;
mod method_timer;
mod method_animation_player;
mod method_tween;
mod free_print_extended;

// ── Phase 10 tests ────────────────────────────────────────────────────────────
mod method_string_extended;
mod method_vector_extended;
mod method_regex;
mod method_file_access;
mod free_load_preload;
mod free_json;

// ── Phase 12 tests ────────────────────────────────────────────────────────────
mod method_node2d_node3d;
mod method_character_body;
mod method_callable;
mod method_vector_integer;
mod method_area2d;

// ── Phase 13 tests ────────────────────────────────────────────────────────────
mod method_rigid_body;
mod method_audio_player;
mod method_array_extended;
mod free_math_extended;
mod method_scene_tree;
mod method_label;

// ── Phase 14 tests ────────────────────────────────────────────────────────────
mod method_color;
mod method_input_extended;
mod method_sprite2d;
mod method_control_ui;
mod method_dict_extended;
mod free_misc;

// ── Phase 15 tests ────────────────────────────────────────────────────────────
mod method_rect2;
mod method_transform2d;
mod method_basis;
mod method_quaternion;
mod method_plane;
mod method_aabb;
mod free_math_phase15;
mod method_ui_widgets;
mod method_camera;

// ── Phase 16 tests ────────────────────────────────────────────────────────────
mod method_transform3d;
mod method_vector4i;
mod array_functional;
mod color_extended;

// ── Phase 17 tests ────────────────────────────────────────────────────────────
mod free_misc_phase17;
mod method_string_phase17;
mod method_array_phase17;
mod method_dict_phase17;

// ── Phase 18 tests ────────────────────────────────────────────────────────────
mod free_scalar_typed;
mod free_math_phase18;
mod free_instance_utils;
