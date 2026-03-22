//! Rust + gdext backend — concrete implementations of `TypeMap`, `ApiMap`,
//! and the `rust_gdext_pipeline()` convenience constructor.
//!
//! Targets: native Rust GDExtension (.dll / .so / .dylib) for Godot 4.6.1 via the
//! `gdext` crate.

use std::sync::OnceLock;
use crate::shared::InferredType;
use crate::type_map::TypeMap;
use crate::api_map::{ApiMap, MappedCall};
use crate::pipeline::Pipeline;
use crate::class_registry::{ClassRegistry, RegistryConfig};

static BUILTIN_REGISTRY: OnceLock<ClassRegistry> = OnceLock::new();

fn builtin_registry() -> &'static ClassRegistry {
    BUILTIN_REGISTRY.get_or_init(|| {
        ClassRegistry::build(RegistryConfig::builtin_only())
            .expect("embedded Godot API JSON must always parse successfully")
    })
}

#[cfg(test)]
mod tests;

// ── RustGdextTypeMap ──────────────────────────────────────────────────────────

pub struct RustGdextTypeMap;

impl TypeMap for RustGdextTypeMap {
    fn map_type(&self, ty: &InferredType) -> String {
        match ty {
            // Primitives
            InferredType::Int         => "i64".into(),
            InferredType::Float       => "f64".into(),
            InferredType::Bool        => "bool".into(),
            InferredType::GdString    => "GString".into(),
            InferredType::StringName  => "StringName".into(),
            InferredType::NodePath    => "NodePath".into(),

            // Math / geometry
            InferredType::Vector2     => "Vector2".into(),
            InferredType::Vector2i    => "Vector2i".into(),
            InferredType::Vector3     => "Vector3".into(),
            InferredType::Vector3i    => "Vector3i".into(),
            InferredType::Vector4     => "Vector4".into(),
            InferredType::Color       => "Color".into(),
            InferredType::Rect2       => "Rect2".into(),
            InferredType::Rect2i      => "Rect2i".into(),
            InferredType::Transform2D => "Transform2D".into(),
            InferredType::Transform3D => "Transform3D".into(),
            InferredType::Basis       => "Basis".into(),
            InferredType::Quaternion  => "Quaternion".into(),
            InferredType::Plane       => "Plane".into(),
            InferredType::Aabb        => "Aabb".into(),
            InferredType::Projection  => "Projection".into(),

            // Collections
            InferredType::TypedArray(elem)      => format!("Array<{}>", self.map_type(elem)),
            InferredType::UntypedArray          => "Array<Variant>".into(),
            InferredType::Dictionary            => "Dictionary".into(),
            InferredType::PackedByteArray       => "PackedByteArray".into(),
            InferredType::PackedInt32Array      => "PackedInt32Array".into(),
            InferredType::PackedInt64Array      => "PackedInt64Array".into(),
            InferredType::PackedFloat32Array    => "PackedFloat32Array".into(),
            InferredType::PackedFloat64Array    => "PackedFloat64Array".into(),
            InferredType::PackedStringArray     => "PackedStringArray".into(),
            InferredType::PackedVector2Array    => "PackedVector2Array".into(),
            InferredType::PackedVector3Array    => "PackedVector3Array".into(),
            InferredType::PackedColorArray      => "PackedColorArray".into(),

            // Misc
            InferredType::Rid       => "Rid".into(),
            InferredType::Callable  => "Callable".into(),
            InferredType::Signal    => "Signal".into(),
            InferredType::Variant   => "Variant".into(),
            InferredType::Void      => "".into(),

            // Object types
            InferredType::Class(name) => format!("Gd<{name}>"),
            InferredType::Optional(inner) => format!("Option<{}>", self.map_type(inner)),

            // Enum / Bitfield
            InferredType::Enum { class: None, name } =>
                format!("godot::global::{name}"),
            InferredType::Enum { class: Some(class), name } =>
                format!("godot::classes::{}::{name}", to_snake_case(class)),
            InferredType::Bitfield { class: None, name } =>
                format!("godot::global::{name}"),
            InferredType::Bitfield { class: Some(class), name } =>
                format!("godot::classes::{}::{name}", to_snake_case(class)),
        }
    }
}

/// Convert `UpperCamelCase` (with optional digits) to `snake_case`.
///
/// Rules:
/// - Insert `_` before an uppercase letter that follows a lowercase letter.
/// - Insert `_` before an uppercase letter that is itself followed by a
///   lowercase letter when the preceding character is also uppercase (handles
///   acronym-boundary: `AESContext` → `aes_context`).
/// - Insert `_` before a digit that follows any alphabetic character.
/// - Digit → uppercase boundary does NOT insert `_` (so `2D` stays `2d`).
fn to_snake_case(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let next = chars.get(i + 1).copied();
        if c.is_uppercase() {
            let boundary = match prev {
                Some(p) if p.is_lowercase() => true,
                Some(p) if p.is_uppercase() => next.map_or(false, |n| n.is_lowercase()),
                _ => false,
            };
            if boundary { out.push('_'); }
            out.extend(c.to_lowercase());
        } else if c.is_ascii_digit() {
            if prev.map_or(false, |p| p.is_alphabetic()) {
                out.push('_');
            }
            out.push(c);
        } else {
            out.push(c);
        }
    }
    out
}

// ── RustGdextApiMap ───────────────────────────────────────────────────────────

pub struct RustGdextApiMap;

/// Format a variadic `godot_print!` / `godot_error!` / `godot_warn!` call.
fn fmt_macro(macro_name: &str, args: &[InferredType]) -> String {
    if args.is_empty() {
        return format!("{macro_name}(\"\")");
    }
    let fmt_str = std::iter::repeat("{}").take(args.len()).collect::<Vec<_>>().join(" ");
    let arg_list: Vec<String> = (0..args.len()).map(|i| format!("{{{i}}}")).collect();
    format!("{macro_name}(\"{fmt_str}\", {})", arg_list.join(", "))
}

/// Build an `Input::singleton().method(args.into(), ...)` expression.
fn input_singleton_call(method: &str, arg_types: &[InferredType]) -> MappedCall {
    let args: Vec<String> = (0..arg_types.len()).map(|i| format!("{{{i}}}.into()")).collect();
    MappedCall::new(format!("Input::singleton().{method}({})", args.join(", ")))
}

/// Known Input singleton method names.
const INPUT_SINGLETON_METHODS: &[&str] = &[
    "is_action_pressed",
    "is_action_just_pressed",
    "is_action_just_released",
    "is_action_released",
    "get_action_strength",
    "get_axis",
    "get_vector",
    "is_anything_pressed",
    // ── Phase 14: extended Input methods ──────────────────────────────────────
    "is_key_pressed",
    "is_mouse_button_pressed",
    "get_mouse_position",
    "warp_mouse",
    "get_last_mouse_velocity",
    "set_action_deadzone",
];

/// Known Node self-methods dispatched through `self.base()` / `self.base_mut()`.
fn map_node_self_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "get_node" =>
            MappedCall::new("self.base().get_node_as::<Node>({0})"),
        "get_node_or_null" =>
            MappedCall::new("self.base().try_get_node_as::<Node>({0})"),
        "has_node" =>
            MappedCall::new("self.base().has_node({0}.into())"),
        "add_child" =>
            MappedCall::new("self.base_mut().add_child({0})"),
        "remove_child" =>
            MappedCall::new("self.base_mut().remove_child({0})"),
        "queue_free" =>
            MappedCall::new("self.base_mut().queue_free()"),
        "get_parent" =>
            MappedCall::new("self.base().get_parent()"),
        "get_tree" =>
            MappedCall::new("self.base().get_tree()"),
        "get_viewport" =>
            MappedCall::new("self.base().get_viewport()"),
        "emit_signal" => {
            // arg 0: signal name → .into()
            // args 1..N: data → .to_variant()
            let data_args: Vec<String> = (1..arg_types.len())
                .map(|i| format!("{{{i}}}.to_variant()"))
                .collect();
            let payload = if data_args.is_empty() {
                "&[]".to_string()
            } else {
                format!("&[{}]", data_args.join(", "))
            };
            MappedCall::new(format!("self.base_mut().emit_signal({{0}}.into(), {payload})"))
        }
        "connect" =>
            MappedCall::new("self.base_mut().connect({0}.into(), {1})"),
        "disconnect" =>
            MappedCall::new("self.base_mut().disconnect({0}.into(), {1})"),
        // ── Phase 9: extended Node methods ────────────────────────────────────
        "set_name" =>
            MappedCall::new("self.base_mut().set_name({0}.into())"),
        "get_name" =>
            MappedCall::new("self.base().get_name()"),
        "find_child" =>
            MappedCall::new("self.base().find_child({0}.into())"),
        "get_child_count" =>
            MappedCall::new("self.base().get_child_count()"),
        "get_child" =>
            MappedCall::new("self.base().get_child({0})"),
        "is_inside_tree" =>
            MappedCall::new("self.base().is_inside_tree()"),
        "set_process" =>
            MappedCall::new("self.base_mut().set_process({0})"),
        "set_physics_process" =>
            MappedCall::new("self.base_mut().set_physics_process({0})"),
        // ── Phase 12: Node2D / Node3D spatial methods ──────────────────────────
        "get_position" =>
            MappedCall::new("self.base().get_position()"),
        "set_position" =>
            MappedCall::new("self.base_mut().set_position({0})"),
        "get_rotation" =>
            MappedCall::new("self.base().get_rotation()"),
        "set_rotation" =>
            MappedCall::new("self.base_mut().set_rotation({0})"),
        "get_scale" =>
            MappedCall::new("self.base().get_scale()"),
        "set_scale" =>
            MappedCall::new("self.base_mut().set_scale({0})"),
        "get_global_position" =>
            MappedCall::new("self.base().get_global_position()"),
        "set_global_position" =>
            MappedCall::new("self.base_mut().set_global_position({0})"),
        "translate" =>
            MappedCall::new("self.base_mut().translate({0})"),
        "rotate" =>
            MappedCall::new("self.base_mut().rotate({0})"),
        "look_at" =>
            MappedCall::new("self.base_mut().look_at({0})"),
        "to_local" =>
            MappedCall::new("self.base().to_local({0})"),
        "to_global" =>
            MappedCall::new("self.base().to_global({0})"),
        // ── Phase 12: CharacterBody2D / CharacterBody3D movement API ───────────
        "move_and_slide" =>
            MappedCall::new("self.base_mut().move_and_slide()"),
        "move_and_collide" =>
            MappedCall::new("self.base_mut().move_and_collide({0})"),
        "is_on_floor" =>
            MappedCall::new("self.base().is_on_floor()"),
        "is_on_wall" =>
            MappedCall::new("self.base().is_on_wall()"),
        "is_on_ceiling" =>
            MappedCall::new("self.base().is_on_ceiling()"),
        "get_slide_collision_count" =>
            MappedCall::new("self.base().get_slide_collision_count()"),
        "get_last_slide_collision" =>
            MappedCall::new("self.base().get_last_slide_collision()"),
        "get_floor_normal" =>
            MappedCall::new("self.base().get_floor_normal()"),
        "get_wall_normal" =>
            MappedCall::new("self.base().get_wall_normal()"),
        "apply_floor_snap" =>
            MappedCall::new("self.base_mut().apply_floor_snap()"),
        // ── Phase 12: Area2D / Area3D overlap queries ──────────────────────────
        "get_overlapping_bodies" =>
            MappedCall::new("self.base().get_overlapping_bodies()"),
        "get_overlapping_areas" =>
            MappedCall::new("self.base().get_overlapping_areas()"),
        "has_overlapping_bodies" =>
            MappedCall::new("self.base().has_overlapping_bodies()"),
        "has_overlapping_areas" =>
            MappedCall::new("self.base().has_overlapping_areas()"),
        "set_monitoring" =>
            MappedCall::new("self.base_mut().set_monitoring({0})"),
        "set_monitorable" =>
            MappedCall::new("self.base_mut().set_monitorable({0})"),
        // ── Phase 13: RigidBody2D / RigidBody3D physics API ───────────────────
        "apply_central_impulse" =>
            MappedCall::new("self.base_mut().apply_central_impulse({0})"),
        "apply_impulse" =>
            MappedCall::new("self.base_mut().apply_impulse({0}, {1})"),
        "apply_central_force" =>
            MappedCall::new("self.base_mut().apply_central_force({0})"),
        "apply_force" =>
            MappedCall::new("self.base_mut().apply_force({0}, {1})"),
        "apply_torque" =>
            MappedCall::new("self.base_mut().apply_torque({0})"),
        "apply_torque_impulse" =>
            MappedCall::new("self.base_mut().apply_torque_impulse({0})"),
        "get_linear_velocity" =>
            MappedCall::new("self.base().get_linear_velocity()"),
        "set_linear_velocity" =>
            MappedCall::new("self.base_mut().set_linear_velocity({0})"),
        "get_angular_velocity" =>
            MappedCall::new("self.base().get_angular_velocity()"),
        "set_angular_velocity" =>
            MappedCall::new("self.base_mut().set_angular_velocity({0})"),
        "get_gravity_scale" =>
            MappedCall::new("self.base().get_gravity_scale()"),
        "set_gravity_scale" =>
            MappedCall::new("self.base_mut().set_gravity_scale({0})"),
        // ── Phase 13: UI / Label / RichTextLabel / CanvasItem methods ─────────
        "set_text" =>
            MappedCall::new("self.base_mut().set_text({0}.into())"),
        "get_text" =>
            MappedCall::new("self.base().get_text()"),
        "append_text" =>
            MappedCall::new("self.base_mut().append_text({0}.into())"),
        "show" =>
            MappedCall::new("self.base_mut().show()"),
        "hide" =>
            MappedCall::new("self.base_mut().hide()"),
        "set_visible" =>
            MappedCall::new("self.base_mut().set_visible({0})"),
        "is_visible" =>
            MappedCall::new("self.base().is_visible()"),
        "clear" =>
            MappedCall::new("self.base_mut().clear()"),
        // ── Phase 14: Sprite2D methods ─────────────────────────────────────────
        "set_texture" =>
            MappedCall::new("self.base_mut().set_texture({0})"),
        "get_texture" =>
            MappedCall::new("self.base().get_texture()"),
        "set_frame" =>
            MappedCall::new("self.base_mut().set_frame({0})"),
        "get_frame" =>
            MappedCall::new("self.base().get_frame()"),
        "set_flip_h" =>
            MappedCall::new("self.base_mut().set_flip_h({0})"),
        "get_flip_h" =>
            MappedCall::new("self.base().get_flip_h()"),
        "set_flip_v" =>
            MappedCall::new("self.base_mut().set_flip_v({0})"),
        "get_flip_v" =>
            MappedCall::new("self.base().get_flip_v()"),
        // ── Phase 14: AnimatedSprite2D methods ────────────────────────────────
        "set_animation" =>
            MappedCall::new("self.base_mut().set_animation({0}.into())"),
        "get_animation" =>
            MappedCall::new("self.base().get_animation()"),
        "play" =>
            MappedCall::new("self.base_mut().play()"),
        "stop" =>
            MappedCall::new("self.base_mut().stop()"),
        // ── Phase 14: Control / UI methods ────────────────────────────────────
        "set_size" =>
            MappedCall::new("self.base_mut().set_size({0})"),
        "get_size" =>
            MappedCall::new("self.base().get_size()"),
        "set_custom_minimum_size" =>
            MappedCall::new("self.base_mut().set_custom_minimum_size({0})"),
        "grab_focus" =>
            MappedCall::new("self.base_mut().grab_focus()"),
        "release_focus" =>
            MappedCall::new("self.base_mut().release_focus()"),
        "has_focus" =>
            MappedCall::new("self.base().has_focus()"),
        _ => return None,
    };
    Some(mc)
}

/// Map Callable value method calls.
fn map_callable_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "is_valid"       => MappedCall::new("{self}.is_valid()"),
        "call"           => {
            if arg_types.is_empty() {
                MappedCall::new("{self}.call(&[])")
            } else {
                let args: Vec<String> = (0..arg_types.len())
                    .map(|i| format!("{{{i}}}.to_variant()"))
                    .collect();
                MappedCall::new(format!("{{self}}.call(&[{}])", args.join(", ")))
            }
        }
        "call_deferred"  => MappedCall::new("{self}.call_deferred(&[])"),
        "bind"           => MappedCall::new("{self}.bind(&[{0}.to_variant()])"),
        "unbind"         => MappedCall::new("{self}.unbind({0})"),
        _ => return None,
    };
    let _ = arg_types;
    Some(mc)
}

/// Map AudioStreamPlayer / AudioStreamPlayer2D / AudioStreamPlayer3D method calls.
fn map_audio_player_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "play"           => MappedCall::new("{self}.play()"),
        "stop"           => MappedCall::new("{self}.stop()"),
        "is_playing"     => MappedCall::new("{self}.is_playing()"),
        "set_volume_db"  => MappedCall::new("{self}.set_volume_db({0})"),
        "get_volume_db"  => MappedCall::new("{self}.get_volume_db()"),
        "set_pitch_scale" => MappedCall::new("{self}.set_pitch_scale({0})"),
        "set_stream"     => MappedCall::new("{self}.set_stream({0})"),
        _ => return None,
    };
    Some(mc)
}

/// Map SceneTree method calls (accessed via get_tree(), not a Node self-method).
fn map_scene_tree_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "change_scene_to_file"   => MappedCall::new("{self}.change_scene_to_file({0}.into())"),
        "change_scene_to_packed" => MappedCall::new("{self}.change_scene_to_packed({0})"),
        "reload_current_scene"   => MappedCall::new("{self}.reload_current_scene()"),
        "quit"                   => MappedCall::new("{self}.quit()"),
        "create_tween"           => MappedCall::new("{self}.create_tween()"),
        "get_root"               => MappedCall::new("{self}.get_root()"),
        _ => return None,
    };
    Some(mc)
}

/// Map Color value method calls.
fn map_color_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "lerp"       => MappedCall::new("{self}.lerp({0}, {1})"),
        "lightened"  => MappedCall::new("{self}.lightened({0})"),
        "darkened"   => MappedCall::new("{self}.darkened({0})"),
        "inverted"   => MappedCall::new("{self}.inverted()"),
        "to_html"    => MappedCall::new("{self}.to_html({0})"),
        "to_rgba32"  => MappedCall::new("{self}.to_rgba32()"),
        "clamp"      => MappedCall::new("{self}.clamp({0}, {1})"),
        _ => return None,
    };
    Some(mc)
}

/// Known singleton class names (other than Input which has its own table).
const SINGLETON_CLASSES: &[&str] = &[
    "AudioServer",
    "RenderingServer",
    "NavigationServer2D",
    "NavigationServer3D",
    "PhysicsServer2D",
    "PhysicsServer3D",
    "ProjectSettings",
    "ResourceLoader",
    "ResourceSaver",
    "Time",
    "OS",
    "Engine",
    "DisplayServer",
    "InputMap",
];

/// Map Vector2/3/4 method calls.
fn map_vector_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        // Zero-arg methods
        "normalized" | "length" | "length_squared" | "angle" | "abs" | "sign" => {
            MappedCall::new(format!("{{self}}.{method}()"))
        }
        // One-arg methods
        "dot" | "cross" | "rotated" | "distance_to" => {
            MappedCall::new(format!("{{self}}.{method}({{0}})"))
        }
        // lerp takes (to, weight)
        "lerp" => MappedCall::new(format!("{{self}}.{method}({{0}}, {{1}})")),
        // Phase 10: extended vector methods — one-arg
        "angle_to" | "direction_to" | "bounce" | "reflect" | "project" | "slide" => {
            MappedCall::new(format!("{{self}}.{method}({{0}})"))
        }
        // Phase 10: move_toward takes (target, delta)
        "move_toward" => MappedCall::new("{self}.move_toward({0}, {1})"),
        _ => return None,
    };
    let _ = arg_types; // suppress unused warning
    Some(mc)
}

/// Map Array method calls.
fn map_array_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "append" | "push_back" => MappedCall::new("{self}.push({0})"),
        "pop_back"             => MappedCall::new("{self}.pop()"),
        "pop_front"            => MappedCall::new("{self}.pop_front()"),
        "push_front"           => MappedCall::new("{self}.push_front({0})"),
        "size"                 => MappedCall::new("{self}.len()"),
        "is_empty"             => MappedCall::new("{self}.is_empty()"),
        "has"                  => MappedCall::new("{self}.contains({0})"),
        "erase"                => MappedCall::new("{self}.erase({0})"),
        "sort"                 => MappedCall::new("{self}.sort()"),
        "reverse"              => MappedCall::new("{self}.reverse()"),
        "clear"                => MappedCall::new("{self}.clear()"),
        "front"                => MappedCall::new("{self}.front()"),
        "back"                 => MappedCall::new("{self}.back()"),
        // ── Phase 13: extended Array methods ──────────────────────────────────
        "duplicate"    => MappedCall::new("{self}.duplicate(false)"),
        "insert"       => MappedCall::new("{self}.insert({0}, {1})"),
        "remove_at"    => MappedCall::new("{self}.remove({0})"),
        "find"         => MappedCall::new("{self}.find({0})"),
        "count"        => MappedCall::new("{self}.count({0})"),
        "shuffle"      => MappedCall::new("{self}.shuffle()"),
        "pick_random"  => MappedCall::new("{self}.pick_random()"),
        "min"          => MappedCall::new("{self}.min()"),
        "max"          => MappedCall::new("{self}.max()"),
        "any"          => MappedCall::new("{self}.any({0})"),
        "all"          => MappedCall::new("{self}.all({0})"),
        "assign"       => MappedCall::new("{self}.assign(&{0})"),
        _ => return None,
    };
    Some(mc)
}

/// Map Dictionary method calls.
fn map_dictionary_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "has"       => MappedCall::new("{self}.contains_key({0})"),
        "get"       => MappedCall::new("{self}.get_or_nil({0})"),
        "keys"      => MappedCall::new("{self}.keys_array()"),
        "values"    => MappedCall::new("{self}.values_array()"),
        "erase"     => MappedCall::new("{self}.remove({0})"),
        "size"      => MappedCall::new("{self}.len()"),
        "is_empty"  => MappedCall::new("{self}.is_empty()"),
        "clear"     => MappedCall::new("{self}.clear()"),
        "merge"     => MappedCall::new("{self}.extend_dictionary({0})"),
        // ── Phase 14: extended Dictionary methods ──────────────────────────────
        "duplicate" => MappedCall::new("{self}.duplicate({0})"),
        "has_all"   => MappedCall::new("{self}.has_all({0})"),
        _ => return None,
    };
    Some(mc)
}

/// Map GString method calls.
fn map_gstring_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "to_lower"     => MappedCall::new("{self}.to_lower()"),
        "to_upper"     => MappedCall::new("{self}.to_upper()"),
        "length"       => MappedCall::new("{self}.len()"),
        "contains"     => MappedCall::new("{self}.contains({0})"),
        "begins_with"  => MappedCall::new("{self}.begins_with({0})"),
        "ends_with"    => MappedCall::new("{self}.ends_with({0})"),
        "split"        => MappedCall::new("{self}.split({0})"),
        "strip_edges"  => MappedCall::new("{self}.trim()"),
        "to_int"       => MappedCall::new("{self}.to_int()"),
        // Phase 10: extended string methods
        "to_float"     => MappedCall::new("{self}.to_float()"),
        "repeat"       => MappedCall::new("{self}.repeat({0})"),
        "substr"       => MappedCall::new("{self}.substr({0}, {1})"),
        "trim_prefix"  => MappedCall::new("{self}.trim_prefix({0})"),
        "trim_suffix"  => MappedCall::new("{self}.trim_suffix({0})"),
        "split_floats" => MappedCall::new("{self}.split_floats({0})"),
        // No direct gdext equivalent — emit a comment stub
        "format"       => MappedCall::new("/* {self}.format({0}) — use format!() manually */"),
        "pad_zeros"    => MappedCall::new("/* {self}.pad_zeros({0}) — use format!(\"{:0>width$}\", {self}, width = {0} as usize) */"),
        "pad_decimals" => MappedCall::new("/* {self}.pad_decimals({0}) — use format!(\"{:.prec$}\", {self}, prec = {0} as usize) */"),
        _ => return None,
    };
    Some(mc)
}

/// Map Packed*Array method calls common to all nine packed array types.
fn map_packed_array_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "append" | "push_back" => MappedCall::new("{self}.push({0})"),
        "pop_back"             => MappedCall::new("{self}.pop()"),
        "size"                 => MappedCall::new("{self}.len()"),
        "is_empty"             => MappedCall::new("{self}.is_empty()"),
        "has"                  => MappedCall::new("{self}.contains({0})"),
        "clear"                => MappedCall::new("{self}.clear()"),
        "sort"                 => MappedCall::new("{self}.sort()"),
        "reverse"              => MappedCall::new("{self}.reverse()"),
        _ => return None,
    };
    Some(mc)
}

/// Map PackedByteArray-only extra methods.
fn map_packed_byte_array_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "get_string_from_utf8" => MappedCall::new("{self}.get_string_from_utf8()"),
        "compress"             => MappedCall::new("{self}.compress({0})"),
        "decompress"           => MappedCall::new("{self}.decompress({0}, {1})"),
        _ => return None,
    };
    Some(mc)
}

/// Map Timer method calls.
fn map_timer_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "start"      => MappedCall::new("{self}.start({0})"),
        "stop"       => MappedCall::new("{self}.stop()"),
        "is_stopped" => MappedCall::new("{self}.is_stopped()"),
        _ => return None,
    };
    Some(mc)
}

/// Map AnimationPlayer method calls.
fn map_animation_player_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "play"                  => MappedCall::new("{self}.play({0}.into())"),
        "stop"                  => MappedCall::new("{self}.stop()"),
        "seek"                  => MappedCall::new("{self}.seek({0}, false)"),
        "is_playing"            => MappedCall::new("{self}.is_playing()"),
        "get_current_animation" => MappedCall::new("{self}.get_current_animation()"),
        _ => return None,
    };
    Some(mc)
}

/// Map Tween method calls.
fn map_tween_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "tween_property" =>
            MappedCall::new("{self}.tween_property({0}, &NodePath::from({1}), {2}.to_variant(), {3})"),
        "tween_method" =>
            MappedCall::new("{self}.tween_method({0}, {1}.to_variant(), {2}.to_variant(), {3})"),
        "set_parallel" => MappedCall::new("{self}.set_parallel(true)"),
        "set_trans"    => MappedCall::new("{self}.set_trans({0})"),
        "set_ease"     => MappedCall::new("{self}.set_ease({0})"),
        "kill"         => MappedCall::new("{self}.stop()"),
        _ => return None,
    };
    Some(mc)
}

/// Map RegEx method calls.
fn map_regex_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "compile"    => MappedCall::new("{self}.compile({0})"),
        "search"     => MappedCall::new("{self}.search({0})"),
        "search_all" => MappedCall::new("{self}.search_all({0})"),
        "sub"        => MappedCall::new("{self}.sub({0}, {1})"),
        _ => return None,
    };
    Some(mc)
}

/// Map FileAccess method calls (including the static `open` constructor).
fn map_file_access_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "open"         => MappedCall::new("FileAccess::open({0}, {1})"),
        "get_as_text"  => MappedCall::new("{self}.get_as_text()"),
        "store_string" => MappedCall::new("{self}.store_string({0})"),
        "close"        => MappedCall::new("{self}.close()"),
        "get_line"     => MappedCall::new("{self}.get_line()"),
        "eof_reached"  => MappedCall::new("{self}.eof_reached()"),
        _ => return None,
    };
    Some(mc)
}

/// Map JSON singleton method calls.
fn map_json_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "parse"     => MappedCall::new("Json::singleton().parse_string({0})"),
        "stringify" => MappedCall::new("Json::singleton().stringify({0})"),
        _ => return None,
    };
    Some(mc)
}

/// Map generic Object methods (has_method, set, get, is_class).
fn map_object_method(method: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
    let mc = match method {
        "has_method" => MappedCall::new("{self}.has_method({0}.into())"),
        "set"        => MappedCall::new("{self}.set({0}.into(), {1})"),
        "get"        => MappedCall::new("{self}.get({0}.into())"),
        "is_class"   => MappedCall::new("{self}.is_class({0})"),
        _ => return None,
    };
    Some(mc)
}

impl ApiMap for RustGdextApiMap {
    fn map_free_call(&self, name: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
        let mc = match name {
            // ── print family ──────────────────────────────────────────────────
            "print"        => MappedCall::new(fmt_macro("godot_print!", arg_types)),
            "printerr"     => MappedCall::new(fmt_macro("godot_error!", arg_types)),
            "push_error"   => MappedCall::new(fmt_macro("godot_error!", arg_types)),
            "push_warning" => MappedCall::new(fmt_macro("godot_warn!", arg_types)),
            // Phase 9: additional print variants
            "print_rich"   => MappedCall::new(fmt_macro("godot_print!", arg_types)),
            "print_debug"  => MappedCall::new(fmt_macro("godot_print!", arg_types)),
            // Phase 9: GDScript-only builtins with no gdext equivalent
            "get_stack"    => MappedCall::new("/* get_stack() is not supported in gdext */"),
            "inst_to_dict" => MappedCall::new("/* inst_to_dict() is not supported in gdext */"),
            "dict_to_inst" => MappedCall::new("/* dict_to_inst() is not supported in gdext */"),

            // ── len ───────────────────────────────────────────────────────────
            "len" => MappedCall::new("{0}.len()"),

            // ── range ─────────────────────────────────────────────────────────
            "range" => match arg_types.len() {
                1 => MappedCall::new("0..{0}"),
                2 => MappedCall::new("{0}..{1}"),
                _ => MappedCall::new("({0}..{1}).step_by({2})"),
            },

            // ── scalar math ───────────────────────────────────────────────────
            "abs"   => MappedCall::new("{0}.abs()"),
            "min"   => MappedCall::new("{0}.min({1})"),
            "max"   => MappedCall::new("{0}.max({1})"),
            "clamp" => MappedCall::new("{0}.clamp({1}, {2})"),
            "floor" => MappedCall::new("{0}.floor()"),
            "ceil"  => MappedCall::new("{0}.ceil()"),
            "round" => MappedCall::new("{0}.round()"),
            "sqrt"  => MappedCall::new("{0}.sqrt()"),

            // pow — always .powf(), cast int args to f64
            "pow" => {
                let base_is_int  = matches!(arg_types.get(0), Some(InferredType::Int));
                let exp_is_int   = matches!(arg_types.get(1), Some(InferredType::Int));
                let base = if base_is_int { "({0} as f64)" } else { "{0}" };
                let exp  = if exp_is_int  { "{1} as f64"  } else { "{1}" };
                MappedCall::new(format!("{base}.powf({exp})"))
            }

            // ── trig ──────────────────────────────────────────────────────────
            "sin"   => MappedCall::new("{0}.sin()"),
            "cos"   => MappedCall::new("{0}.cos()"),
            "tan"   => MappedCall::new("{0}.tan()"),
            "asin"  => MappedCall::new("{0}.asin()"),
            "acos"  => MappedCall::new("{0}.acos()"),
            "atan"  => MappedCall::new("{0}.atan()"),
            "atan2" => MappedCall::new("{0}.atan2({1})"),

            // ── angle / misc math ─────────────────────────────────────────────
            "deg_to_rad" => MappedCall::new("{0}.to_radians()"),
            "rad_to_deg" => MappedCall::new("{0}.to_degrees()"),
            "sign"       => MappedCall::new("{0}.signum()"),
            "is_nan"     => MappedCall::new("{0}.is_nan()"),
            "lerp"       => MappedCall::new("{0} + ({1} - {0}) * {2}"),
            "snapped"    => MappedCall::new("({0} / {1}).round() * {1}"),
            "wrapi"      => MappedCall::new("({0} - {1}).rem_euclid({2} - {1}) + {1}"),
            "wrapf"      => MappedCall::new("({0} - {1}).rem_euclid({2} - {1}) + {1}"),
            // ── Phase 13: extended math ────────────────────────────────────────
            "log"            => MappedCall::new("{0}.ln()"),
            "exp"            => MappedCall::new("{0}.exp()"),
            "is_inf"         => MappedCall::new("{0}.is_infinite()"),
            "fmod"           => MappedCall::new("{0} % {1}"),
            "fposmod"        => MappedCall::new("{0}.rem_euclid({1})"),
            "inverse_lerp"   => MappedCall::new("({2} - {0}) / ({1} - {0})"),
            "is_equal_approx" => MappedCall::new("({0} - {1}).abs() <= f64::EPSILON"),
            "is_zero_approx" => MappedCall::new("{0}.abs() <= f64::EPSILON"),

            // ── type conversion ───────────────────────────────────────────────
            "str"              => MappedCall::new("{0}.to_string()"),
            "int"              => MappedCall::new("{0} as i64"),
            "float"            => MappedCall::new("{0} as f64"),
            "typeof"           => MappedCall::new("{0}.get_type()"),
            "is_instance_valid" => MappedCall::new("{0}.is_instance_valid()"),

            // ── Phase 10: resource loading ────────────────────────────────────
            "load" =>
                MappedCall::new("ResourceLoader::singleton().load({0}.into(), \"\".into(), ResourceLoader::CacheMode::REUSE)"),
            "preload" =>
                MappedCall::new("ResourceLoader::singleton().load({0}.into(), \"\".into(), ResourceLoader::CacheMode::REUSE) /* preload */"),

            // ── random ────────────────────────────────────────────────────────
            "randi" => MappedCall::with_import("rand::random::<i64>()", "use rand;"),
            "randf" => MappedCall::with_import("rand::random::<f64>()", "use rand;"),
            "randi_range" =>
                MappedCall::with_import(
                    "rand::thread_rng().gen_range({0}..={1})",
                    "use rand::Rng;",
                ),
            "randf_range" =>
                MappedCall::with_import(
                    "rand::thread_rng().gen_range({0}..={1})",
                    "use rand::Rng;",
                ),
            "seed" =>
                MappedCall::new("/* seed: not directly supported in rand */"),

            // ── Phase 14: misc builtins ────────────────────────────────────────
            "smoothstep"  => MappedCall::new("godot::global::smoothstep({0}, {1}, {2})"),
            "ease"        => MappedCall::new("godot::global::ease({0}, {1})"),
            "nearest_po2" => MappedCall::new("{0}.next_power_of_two()"),
            "hash"        => MappedCall::new("godot::global::hash({0})"),
            "var_to_str"  => MappedCall::new("godot::global::var_to_str({0})"),
            "str_to_var"  => MappedCall::new("godot::global::str_to_var({0})"),

            _ => return None,
        };
        Some(mc)
    }

    fn map_method_call(
        &self,
        receiver_type: &InferredType,
        method: &str,
        arg_types: &[InferredType],
    ) -> Option<MappedCall> {
        // Input singleton methods
        if let InferredType::Class(class) = receiver_type {
            if class == "Input" && INPUT_SINGLETON_METHODS.contains(&method) {
                return Some(input_singleton_call(method, arg_types));
            }
        }

        // Vector2/3/4 methods (and integer variants Vector2i/Vector3i)
        if matches!(receiver_type,
            InferredType::Vector2  | InferredType::Vector3  | InferredType::Vector4 |
            InferredType::Vector2i | InferredType::Vector3i
        ) {
            if let Some(mc) = map_vector_method(method, arg_types) {
                return Some(mc);
            }
        }

        // Phase 12: Callable value methods
        if matches!(receiver_type, InferredType::Callable) {
            if let Some(mc) = map_callable_method(method, arg_types) {
                return Some(mc);
            }
        }

        // Phase 14: Color value methods
        if matches!(receiver_type, InferredType::Color) {
            if let Some(mc) = map_color_method(method, arg_types) {
                return Some(mc);
            }
        }

        // Array methods
        if matches!(receiver_type, InferredType::UntypedArray | InferredType::TypedArray(_)) {
            if let Some(mc) = map_array_method(method, arg_types) {
                return Some(mc);
            }
        }

        // Dictionary methods
        if matches!(receiver_type, InferredType::Dictionary) {
            if let Some(mc) = map_dictionary_method(method, arg_types) {
                return Some(mc);
            }
        }

        // GString methods
        if matches!(receiver_type, InferredType::GdString) {
            if let Some(mc) = map_gstring_method(method, arg_types) {
                return Some(mc);
            }
        }

        // Phase 9: Packed array methods
        if matches!(receiver_type,
            InferredType::PackedByteArray   |
            InferredType::PackedInt32Array  |
            InferredType::PackedInt64Array  |
            InferredType::PackedFloat32Array|
            InferredType::PackedFloat64Array|
            InferredType::PackedStringArray |
            InferredType::PackedVector2Array|
            InferredType::PackedVector3Array|
            InferredType::PackedColorArray
        ) {
            if matches!(receiver_type, InferredType::PackedByteArray) {
                if let Some(mc) = map_packed_byte_array_method(method, arg_types) {
                    return Some(mc);
                }
            }
            if let Some(mc) = map_packed_array_method(method, arg_types) {
                return Some(mc);
            }
        }

        // Known singleton classes — unknown methods dispatch via ::singleton()
        if let InferredType::Class(class) = receiver_type {
            if SINGLETON_CLASSES.contains(&class.as_str()) {
                let args: Vec<String> = (0..arg_types.len()).map(|i| format!("{{{i}}}")).collect();
                return Some(MappedCall::new(format!(
                    "{}::singleton().{}({})",
                    class, method, args.join(", ")
                )));
            }
        }

        // Phase 13: AudioStreamPlayer / AudioStreamPlayer2D / AudioStreamPlayer3D
        if let InferredType::Class(class) = receiver_type {
            if class == "AudioStreamPlayer"
                || class == "AudioStreamPlayer2D"
                || class == "AudioStreamPlayer3D"
            {
                if let Some(mc) = map_audio_player_method(method, arg_types) {
                    return Some(mc);
                }
            }
        }

        // Phase 13: SceneTree (not a Node subclass — accessed via get_tree())
        if let InferredType::Class(class) = receiver_type {
            if class == "SceneTree" {
                if let Some(mc) = map_scene_tree_method(method, arg_types) {
                    return Some(mc);
                }
            }
        }

        // Phase 9: specific Node subclass APIs (Timer, AnimationPlayer, Tween)
        if let InferredType::Class(class) = receiver_type {
            if class == "Timer" {
                if let Some(mc) = map_timer_method(method, arg_types) {
                    return Some(mc);
                }
            }
            if class == "AnimationPlayer" {
                if let Some(mc) = map_animation_player_method(method, arg_types) {
                    return Some(mc);
                }
            }
            if class == "Tween" {
                if let Some(mc) = map_tween_method(method, arg_types) {
                    return Some(mc);
                }
            }
        }

        // Phase 10: I/O and utility class APIs
        if let InferredType::Class(class) = receiver_type {
            if class == "RegEx" {
                if let Some(mc) = map_regex_method(method, arg_types) {
                    return Some(mc);
                }
            }
            if class == "FileAccess" {
                if let Some(mc) = map_file_access_method(method, arg_types) {
                    return Some(mc);
                }
            }
            if class == "JSON" {
                if let Some(mc) = map_json_method(method, arg_types) {
                    return Some(mc);
                }
            }
        }

        // Node self-methods — for Node subclasses, unknown (user-defined) classes, or
        // the Input singleton (which falls through after its own method check above).
        if let InferredType::Class(class) = receiver_type {
            let reg = builtin_registry();
            // Input always falls through to node self-methods for unrecognised methods.
            // For any other known built-in, only route if it's a Node subclass.
            // Unknown classes (user-defined) are assumed to be Node subclasses.
            let route = class == "Input"
                || !reg.is_known(class)
                || reg.is_subclass_of(class, "Node");
            if route {
                if let Some(mc) = map_node_self_method(method, arg_types) {
                    return Some(mc);
                }
                // Object generic methods for any Node subclass / user class
                return map_object_method(method, arg_types);
            }
        }

        None
    }
}

// ── rust_gdext_pipeline() ─────────────────────────────────────────────────────

pub fn rust_gdext_pipeline() -> Pipeline {
    Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
}
