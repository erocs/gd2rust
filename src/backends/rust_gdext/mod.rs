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
            InferredType::Vector4i    => "Vector4i".into(),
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

            // User-defined enum: maps directly to the enum name
            InferredType::UserEnum { name } => name.clone(),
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

/// Build an `Input::singleton().method(args, ...)` expression.
/// StringName args are passed by reference via arg_exprs auto-& in the codegen;
/// do NOT add an extra & here to avoid &&str for string literal args.
fn input_singleton_call(method: &str, arg_types: &[InferredType]) -> MappedCall {
    let args: Vec<String> = (0..arg_types.len()).map(|i| format!("{{{i}}}")).collect();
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
    "is_key_pressed",
    "is_mouse_button_pressed",
    "get_mouse_position",
    "warp_mouse",
    "get_last_mouse_velocity",
    "set_action_deadzone",
];

/// Look up a GDScript name in a static `(gdscript_name, rust_expression)` table.
/// Returns a `MappedCall` wrapping the matched template, or `None`.
fn table_lookup(table: &[(&str, &str)], key: &str) -> Option<MappedCall> {
    table.iter()
        .find(|(k, _)| *k == key)
        .map(|(_, expr)| MappedCall::new(*expr))
}

/// Known Node self-methods dispatched through `self.base()` / `self.base_mut()`.
fn map_node_self_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    // emit_signal builds its payload dynamically from the argument count.
    if method == "emit_signal" {
        let data_args: Vec<String> = (1..arg_types.len())
            .map(|i| format!("{{{i}}}.to_variant()"))
            .collect();
        let payload = if data_args.is_empty() {
            "&[]".to_string()
        } else {
            format!("&[{}]", data_args.join(", "))
        };
        return Some(MappedCall::new(format!(
            "self.base_mut().emit_signal({{0}}.into(), {payload})"
        )));
    }
    table_lookup(&[
        // ── Core Node ──────────────────────────────────────────────────────────
        ("get_node",           "self.base().get_node_as::<Node>({0})"),
        ("get_node_or_null",   "self.base().try_get_node_as::<Node>({0})"),
        ("has_node",           "self.base().has_node({0}.into())"),
        ("add_child",          "self.base_mut().add_child(&{0})"),
        ("remove_child",       "self.base_mut().remove_child({0})"),
        ("queue_free",         "self.base_mut().queue_free()"),
        ("get_parent",         "self.base().get_parent()"),
        ("get_tree",           "self.base().get_tree()"),
        ("get_viewport",       "self.base().get_viewport()"),
        ("connect",            "self.base_mut().connect({0}.into(), {1})"),
        ("disconnect",         "self.base_mut().disconnect({0}.into(), {1})"),
        ("set_name",           "self.base_mut().set_name({0}.into())"),
        ("get_name",           "self.base().get_name()"),
        ("find_child",         "self.base().find_child({0}.into())"),
        ("get_child_count",    "self.base().get_child_count()"),
        ("get_children",       "self.base().get_children().iter_shared()"),
        ("get_child",          "self.base().get_child({0})"),
        ("duplicate",          "self.base().duplicate_node()"),
        ("is_inside_tree",     "self.base().is_inside_tree()"),
        ("set_process",        "self.base_mut().set_process({0})"),
        ("set_physics_process","self.base_mut().set_physics_process({0})"),
        // ── Node2D / Node3D spatial ────────────────────────────────────────────
        ("get_position",       "self.base().get_position()"),
        ("set_position",       "self.base_mut().set_position({0})"),
        ("get_rotation",       "self.base().get_rotation()"),
        ("set_rotation",       "self.base_mut().set_rotation({0})"),
        ("get_scale",          "self.base().get_scale()"),
        ("set_scale",          "self.base_mut().set_scale({0})"),
        ("get_global_position","self.base().get_global_position()"),
        ("set_global_position","self.base_mut().set_global_position({0})"),
        ("translate",          "self.base_mut().translate({0})"),
        ("rotate",             "self.base_mut().rotate({0})"),
        ("look_at",                 "self.base_mut().look_at({0})"),
        ("look_at_from_position",   "self.base_mut().look_at_from_position({0}, {1})"),
        ("rotate_x",                "self.base_mut().rotate_x(({0}) as f32)"),
        ("rotate_y",                "self.base_mut().rotate_y(({0}) as f32)"),
        ("rotate_z",                "self.base_mut().rotate_z(({0}) as f32)"),
        ("to_local",                "self.base().to_local({0})"),
        ("to_global",               "self.base().to_global({0})"),
        // ── CharacterBody movement ─────────────────────────────────────────────
        ("move_and_slide",           "self.base_mut().move_and_slide()"),
        ("move_and_collide",         "self.base_mut().move_and_collide({0})"),
        ("is_on_floor",              "self.base().is_on_floor()"),
        ("is_on_wall",               "self.base().is_on_wall()"),
        ("is_on_ceiling",            "self.base().is_on_ceiling()"),
        ("get_slide_collision_count","self.base().get_slide_collision_count()"),
        ("get_slide_collision",      "self.base_mut().get_slide_collision({0}).unwrap()"),
        ("get_last_slide_collision", "self.base().get_last_slide_collision()"),
        ("get_floor_normal",         "self.base().get_floor_normal()"),
        ("get_wall_normal",          "self.base().get_wall_normal()"),
        ("apply_floor_snap",         "self.base_mut().apply_floor_snap()"),
        // ── Area2D / Area3D overlap ────────────────────────────────────────────
        ("get_overlapping_bodies","self.base().get_overlapping_bodies()"),
        ("get_overlapping_areas", "self.base().get_overlapping_areas()"),
        ("has_overlapping_bodies","self.base().has_overlapping_bodies()"),
        ("has_overlapping_areas", "self.base().has_overlapping_areas()"),
        ("set_monitoring",        "self.base_mut().set_monitoring({0})"),
        ("set_monitorable",       "self.base_mut().set_monitorable({0})"),
        // ── RigidBody physics ──────────────────────────────────────────────────
        ("apply_central_impulse", "self.base_mut().apply_central_impulse({0})"),
        ("apply_impulse",         "self.base_mut().apply_impulse({0}, {1})"),
        ("apply_central_force",   "self.base_mut().apply_central_force({0})"),
        ("apply_force",           "self.base_mut().apply_force({0}, {1})"),
        ("apply_torque",          "self.base_mut().apply_torque({0})"),
        ("apply_torque_impulse",  "self.base_mut().apply_torque_impulse({0})"),
        ("get_linear_velocity",   "self.base().get_linear_velocity()"),
        ("set_linear_velocity",   "self.base_mut().set_linear_velocity({0})"),
        ("get_angular_velocity",  "self.base().get_angular_velocity()"),
        ("set_angular_velocity",  "self.base_mut().set_angular_velocity({0})"),
        ("get_gravity_scale",     "self.base().get_gravity_scale()"),
        ("set_gravity_scale",     "self.base_mut().set_gravity_scale({0})"),
        // ── CanvasItem / Label / RichTextLabel / UI ────────────────────────────
        ("set_text",              "self.base_mut().set_text({0}.into())"),
        ("get_text",              "self.base().get_text()"),
        ("append_text",           "self.base_mut().append_text({0}.into())"),
        ("show",                  "self.base_mut().show()"),
        ("hide",                  "self.base_mut().hide()"),
        ("set_visible",           "self.base_mut().set_visible({0})"),
        ("is_visible",            "self.base().is_visible()"),
        ("clear",                 "self.base_mut().clear()"),
        // ── Sprite2D ──────────────────────────────────────────────────────────
        ("set_texture",  "self.base_mut().set_texture({0})"),
        ("get_texture",  "self.base().get_texture()"),
        ("set_frame",    "self.base_mut().set_frame({0})"),
        ("get_frame",    "self.base().get_frame()"),
        ("set_flip_h",   "self.base_mut().set_flip_h({0})"),
        ("get_flip_h",   "self.base().get_flip_h()"),
        ("set_flip_v",   "self.base_mut().set_flip_v({0})"),
        ("get_flip_v",   "self.base().get_flip_v()"),
        // ── AnimatedSprite2D ───────────────────────────────────────────────────
        ("set_animation","self.base_mut().set_animation({0}.into())"),
        ("get_animation","self.base().get_animation()"),
        ("play",         "self.base_mut().play()"),
        ("stop",         "self.base_mut().stop()"),
        // ── Control / UI ──────────────────────────────────────────────────────
        ("set_size",                "self.base_mut().set_size({0})"),
        ("get_size",                "self.base().get_size()"),
        ("set_custom_minimum_size", "self.base_mut().set_custom_minimum_size({0})"),
        ("grab_focus",              "self.base_mut().grab_focus()"),
        ("release_focus",           "self.base_mut().release_focus()"),
        ("has_focus",               "self.base().has_focus()"),
        ("set_disabled",    "self.base_mut().set_disabled({0})"),
        ("is_disabled",     "self.base().is_disabled()"),
        ("set_pressed",     "self.base_mut().set_pressed({0})"),
        ("is_pressed",      "self.base().is_pressed()"),
        ("set_placeholder", "self.base_mut().set_placeholder({0}.into())"),
        ("get_placeholder", "self.base().get_placeholder()"),
        ("select_all",      "self.base_mut().select_all()"),
        ("deselect",        "self.base_mut().deselect()"),
        ("set_editable",    "self.base_mut().set_editable({0})"),
        ("is_editable",     "self.base().is_editable()"),
        ("set_value",       "self.base_mut().set_value({0})"),
        ("get_value",       "self.base().get_value()"),
        ("set_min",         "self.base_mut().set_min({0})"),
        ("set_max",         "self.base_mut().set_max({0})"),
        ("make_current",            "self.base_mut().make_current()"),
        ("is_current",              "self.base().is_current()"),
        ("reset_smoothing",         "self.base_mut().reset_smoothing()"),
        ("set_zoom",                "self.base_mut().set_zoom({0})"),
        ("get_zoom",                "self.base().get_zoom()"),
        ("get_camera_transform",    "self.base().get_camera_transform()"),
        ("project_ray_origin",      "self.base().project_ray_origin({0})"),
        ("project_ray_normal",      "self.base().project_ray_normal({0})"),
        // ── Tween creation ────────────────────────────────────────────────────
        ("create_tween",            "self.base_mut().create_tween()"),
    ], method)
}

/// Map Rect2 / Rect2i value method calls.
fn map_rect2_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("abs",             "{self}.abs()"),
        ("encloses",        "{self}.encloses({0})"),
        ("expand",          "{self}.expand({0})"),
        ("get_area",        "{self}.get_area()"),
        ("get_center",      "{self}.get_center()"),
        ("grow",            "{self}.grow({0})"),
        ("grow_individual", "{self}.grow_individual({0}, {1}, {2}, {3})"),
        ("has_point",       "{self}.has_point({0})"),
        ("intersection",    "{self}.intersection({0})"),
        ("intersects",      "{self}.intersects({0})"),
        ("merge",           "{self}.merge({0})"),
    ], method)
}

/// Map Transform2D value method calls.
fn map_transform2d_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("affine_inverse",  "{self}.affine_inverse()"),
        ("get_origin",      "{self}.get_origin()"),
        ("get_rotation",    "{self}.get_rotation()"),
        ("get_scale",       "{self}.get_scale()"),
        ("looking_at",      "{self}.looking_at({0})"),
        ("orthonormalized", "{self}.orthonormalized()"),
        ("rotated",         "{self}.rotated({0})"),
        ("scaled",          "{self}.scaled({0})"),
        ("translated",      "{self}.translated({0})"),
        ("xform",           "{self}.xform({0})"),
        ("xform_inv",       "{self}.xform_inv({0})"),
    ], method)
}

/// Map Basis value method calls.
fn map_basis_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("get_euler",       "{self}.get_euler()"),
        ("inverse",         "{self}.inverse()"),
        ("looking_at",      "{self}.looking_at({0}, {1})"),
        ("orthonormalized", "{self}.orthonormalized()"),
        ("rotated",         "{self}.rotated({0}, {1})"),
        ("scaled",          "{self}.scaled({0})"),
        ("slerp",           "{self}.slerp({0}, {1})"),
        ("transposed",      "{self}.transposed()"),
    ], method)
}

/// Map Quaternion value method calls.
fn map_quaternion_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("angle_to",   "{self}.angle_to({0})"),
        ("dot",        "{self}.dot({0})"),
        ("get_euler",  "{self}.get_euler()"),
        ("inverse",    "{self}.inverse()"),
        ("length",     "{self}.length()"),
        ("normalized", "{self}.normalized()"),
        ("slerp",      "{self}.slerp({0}, {1})"),
    ], method)
}

/// Map Plane value method calls.
fn map_plane_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("distance_to",       "{self}.distance_to({0})"),
        ("has_point",         "{self}.has_point({0}, {1})"),
        ("intersect_3",       "{self}.intersect_3({0}, {1})"),
        ("intersects_ray",    "{self}.intersects_ray({0}, {1})"),
        ("intersects_segment","{self}.intersects_segment({0}, {1})"),
        ("is_point_over",     "{self}.is_point_over({0})"),
        ("normalized",        "{self}.normalized()"),
        ("project",           "{self}.project({0})"),
    ], method)
}

/// Map AABB value method calls.
fn map_aabb_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("abs",         "{self}.abs()"),
        ("encloses",    "{self}.encloses({0})"),
        ("expand",      "{self}.expand({0})"),
        ("get_center",  "{self}.get_center()"),
        ("get_volume",  "{self}.get_volume()"),
        ("grow",        "{self}.grow({0})"),
        ("has_point",   "{self}.has_point({0})"),
        ("intersection","{self}.intersection({0})"),
        ("intersects",  "{self}.intersects({0})"),
        ("merge",       "{self}.merge({0})"),
    ], method)
}

/// Map Callable value method calls.
fn map_callable_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    // `call` builds its argument list dynamically.
    if method == "call" {
        return Some(if arg_types.is_empty() {
            MappedCall::new("{self}.call(&[])")
        } else {
            let args: Vec<String> = (0..arg_types.len())
                .map(|i| format!("{{{i}}}.to_variant()"))
                .collect();
            MappedCall::new(format!("{{self}}.call(&[{}])", args.join(", ")))
        });
    }
    table_lookup(&[
        ("is_valid",      "{self}.is_valid()"),
        ("call_deferred", "{self}.call_deferred(&[])"),
        ("bind",          "{self}.bind(&[{0}.to_variant()])"),
        ("unbind",        "{self}.unbind({0})"),
    ], method)
}

/// Map AudioStreamPlayer / AudioStreamPlayer2D / AudioStreamPlayer3D method calls.
fn map_audio_player_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("get_volume_db",  "{self}.get_volume_db()"),
        ("is_playing",     "{self}.is_playing()"),
        ("play",           "{self}.play()"),
        ("set_pitch_scale","{self}.set_pitch_scale({0})"),
        ("set_stream",     "{self}.set_stream({0})"),
        ("set_volume_db",  "{self}.set_volume_db({0})"),
        ("stop",           "{self}.stop()"),
    ], method)
}

/// Map SceneTree method calls (accessed via get_tree(), not a Node self-method).
fn map_scene_tree_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("change_scene_to_file",   "{self}.change_scene_to_file({0})"),
        ("change_scene_to_packed", "{self}.change_scene_to_packed({0})"),
        ("create_tween",           "{self}.create_tween()"),
        ("get_root",               "{self}.get_root().unwrap()"),
        ("quit",                   "{self}.quit()"),
        ("reload_current_scene",   "{self}.reload_current_scene()"),
    ], method)
}

/// Map Color value method calls.
fn map_color_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("clamp",          "{self}.clamp({0}, {1})"),
        ("darkened",       "{self}.darkened({0})"),
        ("inverted",       "{self}.inverted()"),
        ("lerp",           "{self}.lerp({0}, {1})"),
        ("lightened",      "{self}.lightened({0})"),
        ("to_html",        "{self}.to_html({0})"),
        ("to_rgba32",      "{self}.to_rgba32()"),
        ("blend",          "{self}.blend({0})"),
        ("contrasted",     "{self}.contrasted()"),
        ("get_h",          "{self}.h"),
        ("get_s",          "{self}.s"),
        ("get_v",          "{self}.v"),
        ("to_linear",      "{self}.to_linear()"),
        ("srgb_to_linear", "{self}.srgb_to_linear()"),
        ("linear_to_srgb", "{self}.linear_to_srgb()"),
        ("to_hsv",         "({self}.h, {self}.s, {self}.v)"),
        ("is_equal_approx","{self}.is_equal_approx({0})"),
        ("to_abgr32",      "{self}.to_abgr32()"),
        ("to_rgba64",      "{self}.to_rgba64()"),
    ], method)
}

/// Map Transform3D value method calls.
fn map_transform3d_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("affine_inverse",   "{self}.affine_inverse()"),
        ("get_basis",        "{self}.basis"),
        ("get_origin",       "{self}.origin"),
        ("interpolate_with", "{self}.interpolate_with({0}, {1})"),
        ("inverse",          "{self}.inverse()"),
        ("looking_at",       "{self}.looking_at({0}, {1})"),
        ("orthonormalized",  "{self}.orthonormalized()"),
        ("rotated",          "{self}.rotated({0}, {1})"),
        ("scaled",           "{self}.scaled({0})"),
        ("translated",       "{self}.translated({0})"),
        ("xform",            "{self}.xform({0})"),
        ("xform_inv",        "{self}.xform_inv({0})"),
    ], method)
}

/// Map Vector4i value method calls.
fn map_vector4i_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("abs",            "{self}.abs()"),
        ("clamp",          "{self}.clamp({0}, {1})"),
        ("length_squared", "{self}.length_squared()"),
        ("max_axis_index", "{self}.max_axis_index()"),
        ("min_axis_index", "{self}.min_axis_index()"),
        ("sign",           "{self}.sign()"),
        ("snapped",        "{self}.snapped({0})"),
    ], method)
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
fn map_vector_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        // Zero-arg
        ("abs",            "{self}.abs()"),
        ("angle",          "{self}.angle()"),
        ("length",         "{self}.length()"),
        ("length_squared", "{self}.length_squared()"),
        ("normalized",     "{self}.normalized()"),
        ("sign",           "{self}.sign()"),
        // One-arg
        ("angle_to",    "{self}.angle_to({0})"),
        ("bounce",      "{self}.bounce({0})"),
        ("cross",       "{self}.cross({0})"),
        ("direction_to","{self}.direction_to({0})"),
        ("distance_to", "{self}.distance_to({0})"),
        ("dot",         "{self}.dot({0})"),
        ("project",     "{self}.project({0})"),
        ("reflect",     "{self}.reflect({0})"),
        ("rotated",     "{self}.rotated({0})"),
        ("slide",       "{self}.slide({0})"),
        // Two-arg
        ("lerp",        "{self}.lerp({0}, {1})"),
        ("move_toward", "{self}.move_toward({0}, {1})"),
    ], method)
}

/// Map Array method calls.
fn map_array_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    match method {
        "map" => return Some(MappedCall::new(
            "{ let _c = {0}; Array::from_iter({self}.iter_shared().map(|_x| _c.call(&[_x.to_variant()]))) }"
        )),
        "filter" => return Some(MappedCall::new(
            "{ let _c = {0}; Array::from_iter({self}.iter_shared().filter(|_x| _c.call(&[_x.to_variant()]).to::<bool>().unwrap_or(false))) }"
        )),
        "reduce" => return Some(MappedCall::new(
            "{self}.iter_shared().fold({1}, |_acc, _x| {0}.call(&[_acc.to_variant(), _x.to_variant()]))"
        )),
        _ => {}
    }
    table_lookup(&[
        ("all",        "{self}.all({0})"),
        ("any",        "{self}.any({0})"),
        ("append",     "{self}.push({0})"),
        ("assign",     "{self}.assign(&{0})"),
        ("back",       "{self}.back()"),
        ("clear",      "{self}.clear()"),
        ("count",      "{self}.count({0})"),
        ("duplicate",  "{self}.duplicate(false)"),
        ("erase",      "{self}.erase({0})"),
        ("find",       "{self}.find({0})"),
        ("front",      "{self}.front()"),
        ("has",        "{self}.contains({0})"),
        ("insert",     "{self}.insert({0}, {1})"),
        ("is_empty",   "{self}.is_empty()"),
        ("max",        "{self}.max()"),
        ("min",        "{self}.min()"),
        ("pick_random","{self}.pick_random()"),
        ("pop_back",   "{self}.pop()"),
        ("pop_front",  "{self}.pop_front()"),
        ("push_back",  "{self}.push({0})"),
        ("push_front", "{self}.push_front({0})"),
        ("remove_at",  "{self}.remove({0})"),
        ("reverse",    "{self}.reverse()"),
        ("shuffle",    "{self}.shuffle()"),
        ("size",       "{self}.len()"),
        ("sort",          "{self}.sort()"),
        ("binary_search", "{self}.binary_search({0})"),
        ("find_last",     "{self}.rfind({0}, None)"),
        ("fill",          "{self}.fill({0})"),
        ("resize",        "{self}.resize({0} as usize)"),
        ("rfind",         "{self}.rfind({0}, None)"),
        ("sort_custom",   "{ let _c = {0}; {self}.sort_unstable_by(|_a, _b| if _c.call(&[_a.clone(), _b.clone()]).to::<bool>().unwrap_or(false) {{ std::cmp::Ordering::Less }} else {{ std::cmp::Ordering::Greater }}); }"),
        ("make_read_only","/* TODO: make_read_only() - not directly supported in gdext; arrays are always mutable in Rust */"),
        ("is_read_only",  "false /* TODO: is_read_only() always returns false in gdext */"),
    ], method)
}

/// Map Dictionary method calls.
fn map_dictionary_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("clear",          "{self}.clear()"),
        ("duplicate",      "{self}.duplicate({0})"),
        ("erase",          "{self}.remove({0})"),
        ("get",            "{self}.get_or_nil({0})"),
        ("has",            "{self}.contains_key({0})"),
        ("has_all",        "{self}.has_all({0})"),
        ("is_empty",       "{self}.is_empty()"),
        ("keys",           "{self}.keys_array()"),
        ("merge",          "{self}.extend_dictionary({0})"),
        ("size",           "{self}.len()"),
        ("values",         "{self}.values_array()"),
        ("find_key",       "{self}.find_key({0})"),
        ("get_or_add",     "{ let _k = {0}.to_variant(); if !{self}.contains_key(_k.clone()) {{ {self}.insert(_k.clone(), {1}.to_variant()); }} {self}.get_or_nil(_k) }"),
        ("make_read_only", "/* TODO: make_read_only() - not directly supported in gdext; dictionaries are always mutable in Rust */"),
        ("is_read_only",   "false /* TODO: is_read_only() always returns false in gdext */"),
    ], method)
}

/// Map GString method calls.
fn map_gstring_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("begins_with", "{self}.begins_with({0})"),
        ("contains",    "{self}.contains({0})"),
        ("ends_with",   "{self}.ends_with({0})"),
        ("format",      "/* TODO: {self}.format({0}) - use format!() with named placeholders manually */"),
        ("length",      "{self}.len()"),
        ("pad_decimals","/* TODO: {self}.pad_decimals({0}) - use format!(\"{:.prec$}\", {self}, prec = {0} as usize) */"),
        ("pad_zeros",   "/* TODO: {self}.pad_zeros({0}) - use format!(\"{:0>width$}\", {self}, width = {0} as usize) */"),
        ("repeat",      "{self}.repeat({0})"),
        ("split",       "{self}.split({0})"),
        ("split_floats","{self}.split_floats({0})"),
        ("strip_edges", "{self}.trim()"),
        ("substr",      "{self}.substr({0}, {1})"),
        ("to_float",    "{self}.to_float()"),
        ("to_int",      "{self}.to_int()"),
        ("to_lower",    "{self}.to_lower()"),
        ("to_upper",    "{self}.to_upper()"),
        ("trim_prefix", "{self}.trim_prefix({0})"),
        ("trim_suffix", "{self}.trim_suffix({0})"),
        ("get_slice",   "{self}.get_slice({0}, {1} as i64)"),
        ("get_slicec",  "{self}.get_slicec({0} as i64, {1} as i64)"),
        ("count",       "{self}.count({0})"),
        ("countn",      "{self}.countn({0})"),
        ("rfind",       "{self}.rfind({0})"),
        ("findn",       "{self}.findn({0})"),
        ("left",        "{self}.left({0} as i64)"),
        ("right",       "{self}.right({0} as i64)"),
        ("indent",      "{self}.indent({0})"),
    ], method)
}

/// Map Packed*Array method calls common to all nine packed array types.
fn map_packed_array_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("append",   "{self}.push({0})"),
        ("clear",    "{self}.clear()"),
        ("has",      "{self}.contains({0})"),
        ("is_empty", "{self}.is_empty()"),
        ("pop_back", "{self}.pop()"),
        ("push_back","{self}.push({0})"),
        ("reverse",  "{self}.reverse()"),
        ("size",     "{self}.len()"),
        ("sort",     "{self}.sort()"),
    ], method)
}

/// Map PackedByteArray-only extra methods.
fn map_packed_byte_array_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("compress",           "{self}.compress({0})"),
        ("decompress",         "{self}.decompress({0}, {1})"),
        ("get_string_from_utf8","{self}.get_string_from_utf8()"),
    ], method)
}

/// Map Timer method calls.
fn map_timer_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    if method == "start" {
        // gdext Timer::start() takes no required args; optional duration uses start_ex().
        return Some(if arg_types.is_empty() {
            MappedCall::new("{self}.start()")
        } else {
            MappedCall::new("{self}.start_ex().time_sec({0} as f64).done()")
        });
    }
    table_lookup(&[
        ("is_stopped", "{self}.is_stopped()"),
        ("stop",       "{self}.stop()"),
    ], method)
}

/// Map AnimationPlayer method calls.
fn map_animation_player_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    if method == "play" && !arg_types.is_empty() {
        // gdext 0.4.x: play() takes no required args; named animation uses play_ex() builder.
        // - GdString arg ({0} = &gstring): needs explicit From conversion since &GString: AsArg<StringName>
        //   is not implemented, but StringName: From<&GString> is.
        // - StringName/&str arg ({0} = &name or "literal"): passes directly as AsArg<StringName>.
        // play_ex().name() takes impl AsArg<StringName>.
        // StringName: ToGodot with Pass=ByRef → &StringName implements AsArg<StringName>.
        // - GdString arg: {0} is &GString; convert via &StringName::from(&gstring).
        // - StringName arg: {0} is already &StringName — pass directly.
        let template = if matches!(arg_types[0], InferredType::GdString) {
            "{self}.play_ex().name(&StringName::from({0})).done()"
        } else {
            "{self}.play_ex().name({0}).done()"
        };
        return Some(MappedCall::new(template));
    }
    table_lookup(&[
        ("get_current_animation", "{self}.get_current_animation()"),
        ("is_playing",            "{self}.is_playing()"),
        // gdext 0.4.x: seek(seconds: f64) — one required arg only; update/update_only are optional.
        ("seek",                  "{self}.seek({0})"),
        ("stop",                  "{self}.stop()"),
    ], method)
}

/// Map Tween method calls.
fn map_tween_method(method: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
    if method == "tween_property" {
        // arg[1] is the property path. When it is already a NodePath (e.g. from a ^"..." literal),
        // the codegen auto-prepends & making it &NodePath — pass through as {1} directly.
        // For non-NodePath types the arg needs wrapping in &NodePath::from({1}).
        let path_expr = if arg_types.get(1) == Some(&InferredType::NodePath) {
            "{1}"
        } else {
            "&NodePath::from({1})"
        };
        let template = format!("{{self}}.tween_property({{0}}, {path_expr}, &{{2}}.to_variant(), {{3}})");
        return Some(MappedCall::new(template));
    }
    table_lookup(&[
        ("kill",             "{self}.stop()"),
        ("set_ease",         "{self}.set_ease({0})"),
        ("set_parallel",     "{self}.set_parallel(true)"),
        ("set_trans",        "{self}.set_trans({0})"),
        ("tween_callback",   "{self}.tween_callback(&self.base().callable(\"{0}\"))"),
        ("tween_method",     "{self}.tween_method({0}, {1}.to_variant(), {2}.to_variant(), {3})"),
    ], method)
}

/// Map RegEx method calls.
fn map_regex_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("compile",   "{self}.compile({0})"),
        ("search",    "{self}.search({0})"),
        ("search_all","{self}.search_all({0})"),
        ("sub",       "{self}.sub({0}, {1})"),
    ], method)
}

/// Map FileAccess method calls (including the static `open` constructor).
fn map_file_access_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("close",        "{self}.close()"),
        ("eof_reached",  "{self}.eof_reached()"),
        ("get_as_text",  "{self}.get_as_text()"),
        ("get_line",     "{self}.get_line()"),
        ("open",         "FileAccess::open({0}, {1})"),
        ("store_string", "{self}.store_string({0})"),
    ], method)
}

/// Map JSON singleton method calls.
fn map_json_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("parse",    "Json::singleton().parse_string({0})"),
        ("stringify","Json::singleton().stringify({0})"),
    ], method)
}

/// Map generic Object methods (has_method, set, get, is_class).
fn map_object_method(method: &str, _: &[InferredType]) -> Option<MappedCall> {
    table_lookup(&[
        ("get",         "{self}.get({0}.into())"),
        ("has_method",  "{self}.has_method({0}.into())"),
        ("is_class",    "{self}.is_class({0})"),
        ("set",         "{self}.set({0}.into(), {1})"),
        // Node methods callable on any Object via cast (safe when colliders are Nodes)
        // StringName args must be passed by reference (AsArg<StringName> is ByRef)
        ("is_in_group", "{self}.cast::<Node>().is_in_group(&{0})"),
        ("add_to_group","{ let mut _n = {self}.cast::<Node>(); _n.add_to_group(&{0}) }"),
    ], method)
}

/// Dynamic dispatch for unknown methods on an untyped `Gd<Object>` receiver.
/// Returns `Variant`; usable as a statement or where Variant is acceptable.
fn map_object_dynamic(method: &str, arg_types: &[InferredType]) -> MappedCall {
    let variant_args: Vec<String> = (0..arg_types.len()).map(|i| format!("{{{i}}}.to_variant()")).collect();
    MappedCall::new(format!(
        "{{self}}.call(&StringName::from(\"{method}\"), &[{}])",
        variant_args.join(", ")
    ))
}

impl ApiMap for RustGdextApiMap {
    fn map_free_call(&self, name: &str, arg_types: &[InferredType]) -> Option<MappedCall> {
        // ── print family (fmt_macro) ───────────────────────────────────────────
        match name {
            "print" | "print_rich" | "print_debug" | "print_verbose" =>
                return Some(MappedCall::new(fmt_macro("godot_print!", arg_types))),
            "printerr" | "push_error" =>
                return Some(MappedCall::new(fmt_macro("godot_error!", arg_types))),
            "push_warning" =>
                return Some(MappedCall::new(fmt_macro("godot_warn!", arg_types))),
            _ => {}
        }

        // ── range (arity-dependent) ────────────────────────────────────────────
        if name == "range" {
            return Some(match arg_types.len() {
                1 => MappedCall::new("0..{0}"),
                2 => MappedCall::new("{0}..{1}"),
                _ => MappedCall::new("({0}..{1}).step_by({2})"),
            });
        }

        // ── pow (type-dependent) ──────────────────────────────────────────────
        if name == "pow" {
            let base = if matches!(arg_types.get(0), Some(InferredType::Int)) { "({0} as f64)" } else { "{0}" };
            let exp  = if matches!(arg_types.get(1), Some(InferredType::Int)) { "{1} as f64"  } else { "{1}" };
            return Some(MappedCall::new(format!("{base}.powf({exp})")));
        }

        // ── rand — route to godot::global (no external crate needed) ─────────
        match name {
            "randi"       => return Some(MappedCall::new("godot::global::randi()")),
            "randf"       => return Some(MappedCall::new("godot::global::randf()")),
            "randi_range" => return Some(MappedCall::new("godot::global::randi_range({0}, {1})")),
            "randf_range" => return Some(MappedCall::new("godot::global::randf_range(({0}) as f64, ({1}) as f64)")),
            _ => {}
        }

        // ── everything else: pure string-to-string table ──────────────────────
        table_lookup(&[
            // len
            ("len",              "{0}.len()"),
            // scalar math
            ("abs",              "{0}.abs()"),
            ("min",              "{0}.min({1})"),
            ("max",              "{0}.max({1})"),
            ("clamp",            "{0}.clamp({1}, {2})"),
            ("floor",            "{0}.floor()"),
            ("ceil",             "{0}.ceil()"),
            ("round",            "{0}.round()"),
            ("sqrt",             "{0}.sqrt()"),
            // trig
            ("sin",              "{0}.sin()"),
            ("cos",              "{0}.cos()"),
            ("tan",              "{0}.tan()"),
            ("asin",             "{0}.asin()"),
            ("acos",             "{0}.acos()"),
            ("atan",             "{0}.atan()"),
            ("atan2",            "{0}.atan2({1})"),
            // angle / misc math
            ("deg_to_rad",       "{0}.to_radians()"),
            ("rad_to_deg",       "{0}.to_degrees()"),
            ("sign",             "{0}.signum()"),
            ("is_nan",           "{0}.is_nan()"),
            ("lerp",             "{0} + ({1} - {0}) * {2}"),
            ("snapped",          "({0} / {1}).round() * {1}"),
            ("wrapi",            "({0} - {1}).rem_euclid({2} - {1}) + {1}"),
            ("wrapf",            "({0} - {1}).rem_euclid({2} - {1}) + {1}"),
            ("log",              "{0}.ln()"),
            ("exp",              "{0}.exp()"),
            ("is_inf",           "{0}.is_infinite()"),
            ("fmod",             "{0} % {1}"),
            ("fposmod",          "{0}.rem_euclid({1})"),
            ("inverse_lerp",     "({2} - {0}) / ({1} - {0})"),
            ("is_equal_approx",  "({0} - {1}).abs() <= f64::EPSILON"),
            ("is_zero_approx",   "({0} as f64).abs() <= f64::EPSILON"),
            // type conversion
            ("str",              "GString::from({0}.to_string().as_str())"),
            ("int",              "{0} as i64"),
            ("float",            "{0} as f64"),
            ("typeof",           "{0}.get_type()"),
            ("is_instance_valid","{0}.is_instance_valid()"),
            // resource loading
            ("load",    "ResourceLoader::singleton().load({0}.into(), \"\".into(), ResourceLoader::CacheMode::REUSE)"),
            ("preload", "ResourceLoader::singleton().load({0}.into(), \"\".into(), ResourceLoader::CacheMode::REUSE)"),
            // random (no import)
            ("seed",             "/* TODO: seed() - not directly supported; use rand::SeedableRng instead */"),
            // GDScript-only
            ("get_stack",        "/* TODO: get_stack() - not supported in gdext */"),
            ("inst_to_dict",     "/* TODO: inst_to_dict() - not supported in gdext */"),
            ("dict_to_inst",     "/* TODO: dict_to_inst() - not supported in gdext */"),
            ("smoothstep",       "godot::global::smoothstep({0}, {1}, {2})"),
            ("ease",             "godot::global::ease({0}, {1})"),
            ("nearest_po2",      "{0}.next_power_of_two()"),
            ("hash",             "godot::global::hash({0})"),
            ("var_to_str",       "godot::global::var_to_str({0})"),
            ("str_to_var",       "godot::global::str_to_var({0})"),
            ("posmod",              "{0}.rem_euclid({1})"),
            ("move_toward",         "godot::global::move_toward(({0}) as f64, ({1}) as f64, ({2}) as f64)"),
            ("pingpong",            "godot::global::pingpong({0}, {1})"),
            ("cubic_interpolate",   "godot::global::cubic_interpolate({0}, {1}, {2}, {3}, {4})"),
            ("bezier_interpolate",  "godot::global::bezier_interpolate({0}, {1}, {2}, {3}, {4})"),
            ("db_to_linear",        "10f64.powf({0} / 20.0)"),
            ("linear_to_db",        "20.0 * {0}.log10()"),
            ("lerp_angle",          "godot::global::lerp_angle({0}, {1}, {2})"),
            ("remap",               "godot::global::remap({0}, {1}, {2}, {3}, {4})"),
            ("char",                "char::from_u32({0} as u32).map(|c| c.to_string()).unwrap_or_default()"),
            ("ord",                 "{0}.chars().next().map(|c| c as i64).unwrap_or(0)"),
            ("bytes_to_var",        "godot::global::bytes_to_var({0})"),
            ("var_to_bytes",        "godot::global::var_to_bytes({0})"),
            ("type_string",         "godot::global::type_string({0})"),
            ("is_same",             "godot::global::is_same(&{0}, &{1})"),
            ("absf",     "{0}.abs()"),
            ("absi",     "{0}.abs()"),
            ("ceilf",    "{0}.ceil()"),
            ("ceili",    "{0}.ceil() as i64"),
            ("floorf",   "{0}.floor()"),
            ("floori",   "{0}.floor() as i64"),
            ("roundf",   "{0}.round()"),
            ("roundi",   "{0}.round() as i64"),
            ("clampf",   "{0}.clamp({1}, {2})"),
            ("clampi",   "{0}.clamp({1}, {2})"),
            ("minf",     "({0} as f64).min({1} as f64)"),
            ("mini",     "{0}.min({1})"),
            ("maxf",     "{0}.max({1})"),
            ("maxi",     "{0}.max({1})"),
            ("signf",    "{0}.signum()"),
            ("signi",    "{0}.signum()"),
            ("snappedf", "({0} / {1}).round() * {1}"),
            ("snappedi", "(({0} / {1} as f64).round() as i64) * {1}"),
            ("lerpf",    "{0} + ({1} - {0}) * {2}"),
            ("sinh",     "{0}.sinh()"),
            ("cosh",     "{0}.cosh()"),
            ("tanh",     "{0}.tanh()"),
            ("angle_difference",              "godot::global::angle_difference({0}, {1})"),
            ("is_finite",                     "{0}.is_finite()"),
            ("bezier_derivative",             "godot::global::bezier_derivative({0}, {1}, {2}, {3}, {4})"),
            ("cubic_interpolate_angle",       "godot::global::cubic_interpolate_angle({0}, {1}, {2}, {3}, {4})"),
            ("cubic_interpolate_in_time",     "godot::global::cubic_interpolate_in_time({0}, {1}, {2}, {3}, {4}, {5}, {6}, {7})"),
            ("cubic_interpolate_angle_in_time", "godot::global::cubic_interpolate_angle_in_time({0}, {1}, {2}, {3}, {4}, {5}, {6}, {7})"),
            ("rotate_toward",                 "godot::global::rotate_toward({0}, {1}, {2})"),
            ("is_instance_of",        "/* TODO: is_instance_of() - use 'is' pattern matching or .is_class() instead */"),
            ("is_instance_id_valid",  "InstanceId::try_from_i64({0}).is_some()"),
            ("Color8",                "Color::from_rgba8({0} as u8, {1} as u8, {2} as u8, {3} as u8)"),
            ("error_string",          "godot::global::error_string({0})"),
            ("printraw",              "print!(\"{{}}\", {0})"),
            ("print_stack",           "/* TODO: print_stack() - not supported in gdext */"),
            ("randomize",             "/* TODO: randomize() - use godot::global::randomize() instead */"),
            ("bytes_to_var_with_objects", "godot::global::bytes_to_var_with_objects({0})"),
            // Fix B — GDScript constructor calls → Rust ::new() / from_*()
            // Vector2/3/4 components are f32 in gdext; GDScript floats are f64 — cast required.
            // Wrap args in () to avoid operator-precedence bugs (e.g. `a * b as f32` = `a * (b as f32)`).
            // Vector2i/3i/4i components are i32; GDScript ints are i64 — cast required.
            ("Vector2",   "Vector2::new(({0}) as f32, ({1}) as f32)"),
            ("Vector2i",  "Vector2i::new(({0}) as i32, ({1}) as i32)"),
            ("Vector3",   "Vector3::new(({0}) as f32, ({1}) as f32, ({2}) as f32)"),
            ("Vector3i",  "Vector3i::new(({0}) as i32, ({1}) as i32, ({2}) as i32)"),
            ("Vector4",   "Vector4::new(({0}) as f32, ({1}) as f32, ({2}) as f32, ({3}) as f32)"),
            ("Vector4i",  "Vector4i::new(({0}) as i32, ({1}) as i32, ({2}) as i32, ({3}) as i32)"),
            ("Color",     "Color::from_rgba({0}, {1}, {2}, {3})"),
            ("Basis",     "Basis::from_cols({0}, {1}, {2})"),
            ("NodePath",  "NodePath::from({0})"),
        ], name)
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
                // get_axis and get_action_strength return f32 in gdext; cast to f64 to match
                // GDScript's float semantics so the result can be used in f64 arithmetic.
                if matches!(method, "get_axis" | "get_action_strength") {
                    let args: Vec<String> = (0..arg_types.len()).map(|i| format!("{{{i}}}")).collect();
                    return Some(MappedCall::new(format!("Input::singleton().{method}({}) as f64", args.join(", "))));
                }
                return Some(input_singleton_call(method, arg_types));
            }
        }

        // Vector2/3/4 methods (and integer variants Vector2i/Vector3i/Vector4i)
        if matches!(receiver_type,
            InferredType::Vector2  | InferredType::Vector3  | InferredType::Vector4 |
            InferredType::Vector2i | InferredType::Vector3i | InferredType::Vector4i
        ) {
            if let Some(mc) = map_vector_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Callable) {
            if let Some(mc) = map_callable_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Transform3D) {
            if let Some(mc) = map_transform3d_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Vector4i) {
            if let Some(mc) = map_vector4i_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Color) {
            if let Some(mc) = map_color_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Rect2 | InferredType::Rect2i) {
            if let Some(mc) = map_rect2_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Transform2D) {
            if let Some(mc) = map_transform2d_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Basis) {
            if let Some(mc) = map_basis_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Quaternion) {
            if let Some(mc) = map_quaternion_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Plane) {
            if let Some(mc) = map_plane_method(method, arg_types) {
                return Some(mc);
            }
        }

        if matches!(receiver_type, InferredType::Aabb) {
            if let Some(mc) = map_aabb_method(method, arg_types) {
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

        if let InferredType::Class(class) = receiver_type {
            if class == "SceneTree" {
                if let Some(mc) = map_scene_tree_method(method, arg_types) {
                    return Some(mc);
                }
            }
        }

        if let InferredType::Class(class) = receiver_type {
            // PackedScene::instantiate() returns Option<Gd<Node>> in gdext;
            // GDScript always assumes non-null so unwrap immediately.
            if class == "PackedScene" && method == "instantiate" {
                return Some(MappedCall::new("{self}.instantiate().unwrap()"));
            }
            // Node.duplicate() is deprecated in gdext; use duplicate_node() which returns Gd<T>
            // directly (not Option). Applies to all Node subclasses.
            if method == "duplicate" && builtin_registry().is_subclass_of(class, "Node") {
                return Some(MappedCall::new("{self}.duplicate_node()"));
            }
        }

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

        // KinematicCollision2D/3D methods that return Option<Gd<T>> in gdext need .unwrap()
        if let InferredType::Class(class) = receiver_type {
            if class == "KinematicCollision3D" || class == "KinematicCollision2D" {
                if matches!(method, "get_collider") {
                    return Some(MappedCall::new("{self}.get_collider().unwrap()"));
                }
            }
        }

        // InputEvent methods — arg is StringName; arg_exprs auto-& handles refs for variables,
        // and string literals are already &str which satisfies AsArg<StringName> directly.
        // Do NOT add an extra & here as that would produce &&str for string literal args.
        if let InferredType::Class(class) = receiver_type {
            if class.contains("InputEvent") {
                let mc = match method {
                    "is_action_pressed"      => Some(MappedCall::new("{self}.is_action_pressed({0})")),
                    "is_action_just_pressed" => Some(MappedCall::new("{self}.is_action_just_pressed({0})")),
                    "is_action_released"     => Some(MappedCall::new("{self}.is_action_released({0})")),
                    "is_action_just_released"=> Some(MappedCall::new("{self}.is_action_just_released({0})")),
                    "is_action"              => Some(MappedCall::new("{self}.is_action({0})")),
                    _ => None,
                };
                if let Some(mc) = mc { return Some(mc); }
            }
        }

        // Gd<Node> receivers: cast to specific subtype for CanvasItem/Timer methods
        if let InferredType::Class(class) = receiver_type {
            if class == "Node" {
                let mc = match method {
                    "hide"  => Some(MappedCall::with_import("{self}.cast::<CanvasItem>().hide()", "use godot::classes::CanvasItem;")),
                    "show"  => Some(MappedCall::with_import("{self}.cast::<CanvasItem>().show()", "use godot::classes::CanvasItem;")),
                    "stop"  => Some(MappedCall::with_import("{self}.cast::<Timer>().stop()", "use godot::classes::Timer;")),
                    "start" => Some(MappedCall::with_import("{self}.cast::<Timer>().start()", "use godot::classes::Timer;")),
                    _ => None,
                };
                if let Some(mc) = mc { return Some(mc); }
            }
        }

        // Methods on untyped Gd<Object> receivers: check known table, then dynamic dispatch
        if let InferredType::Class(class) = receiver_type {
            if class == "Object" {
                if let Some(mc) = map_object_method(method, arg_types) {
                    return Some(mc);
                }
                // Unknown method on bare Object: use dynamic dispatch via Gd::call()
                return Some(map_object_dynamic(method, arg_types));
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

    fn is_godot_builtin_class(&self, name: &str) -> bool {
        builtin_registry().is_known(name)
    }

    fn map_property_setter(
        &self,
        receiver_type: &InferredType,
        prop: &str,
        receiver_str: &str,
        val_str: &str,
    ) -> Option<String> {
        if let InferredType::Class(class) = receiver_type {
            // Control anchor properties: anchor_bottom/top/left/right → set_anchor(Side, value).
            // gdext exposes set_anchor(side, anchor, keep_offsets, push_opposite_anchor).
            if builtin_registry().is_subclass_of(class, "Control") || class == "Control" {
                let side = match prop {
                    "anchor_bottom" => Some("BOTTOM"),
                    "anchor_top"    => Some("TOP"),
                    "anchor_left"   => Some("LEFT"),
                    "anchor_right"  => Some("RIGHT"),
                    _ => None,
                };
                if let Some(side_name) = side {
                    return Some(format!(
                        "{receiver_str}.set_anchor(godot::builtin::Side::{side_name}, {val_str})"
                    ));
                }
            }
            // Light3D and subclasses use set_param(Param::ENERGY, value) for light_energy,
            // not a direct set_light_energy() method.
            if builtin_registry().is_subclass_of(class, "Light3D") {
                let param = match prop {
                    "light_energy"          => Some("ENERGY"),
                    "light_indirect_energy" => Some("INDIRECT_ENERGY"),
                    "light_specular"        => Some("SPECULAR"),
                    _ => None,
                };
                if let Some(param_name) = param {
                    return Some(format!(
                        "{receiver_str}.set_param(light_3d::Param::{param_name}, {val_str} as f32)"
                    ));
                }
            }
        }
        None
    }

    fn resolve_property_getter(&self, class: &str, prop: &str) -> Option<String> {
        builtin_registry().resolve_property_getter(class, prop)
    }

    fn resolve_property_setter(&self, class: &str, prop: &str) -> Option<String> {
        builtin_registry().resolve_property_setter(class, prop)
    }
}

// ── rust_gdext_pipeline() ─────────────────────────────────────────────────────

pub fn rust_gdext_pipeline() -> Pipeline {
    Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
}
