use super::*;

#[test]
fn test_onready_with_dollar_default_generates_init_with_none() {
    // gdext requires explicit fn init for all registered classes.
    // @onready fields must be set to None in init() and assigned in fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var node: Node = $MyNode\n"
    );
    assert!(
        src.source.contains("fn init("),
        "expected 'fn init(' for onready-only class:\n{}", src.source
    );
    assert!(
        src.source.contains("node: None"),
        "onready field must be initialized to None in fn init():\n{}", src.source
    );
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' for onready initialisation:\n{}", src.source
    );
}

#[test]
fn test_onready_field_type_is_option_gd() {
    // @onready vars must be emitted as Option<Gd<T>>, not Gd<T>.
    let src = full_pipeline("extends Node\nclass_name Demo\n@onready var label: Label\n");
    assert!(
        src.source.contains("Option<Gd<Label>>"),
        "expected 'Option<Gd<Label>>' as field type; got:\n{}", src.source
    );
}

#[test]
fn test_onready_field_has_no_onready_attribute() {
    // #[onready] must NOT be emitted on the struct field.
    // The assignment happens in fn ready() instead.
    let src = full_pipeline("extends Node\nclass_name Demo\n@onready var label: Label\n");
    assert!(
        !src.source.contains("#[onready]"),
        "expected no '#[onready]' attribute on field; got:\n{}", src.source
    );
}

#[test]
fn test_onready_with_dollar_default_assigns_in_ready() {
    // @onready var n: Node = $MyNode must assign self.n in fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var node: Node = $MyNode\n"
    );
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("self.node"),
        "expected 'self.node' assignment in fn ready:\n{}", src.source
    );
}

#[test]
fn test_onready_without_default_path_assigns_none_or_default() {
    // @onready var n: Node (no $path default) must assign None or Default::default()
    // for the field inside fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var node: Node\n"
    );
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("self.node = None") || src.source.contains("self.node = Default::default()"),
        "expected 'self.node = None' or 'self.node = Default::default()' in fn ready:\n{}", src.source
    );
}

#[test]
fn test_onready_ready_method_created_when_absent() {
    // A class with only @onready fields and no explicit _ready() must have
    // fn ready() synthesised by codegen.
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var hp_bar: Node\n"
    );
    assert!(
        src.source.contains("fn ready("),
        "expected synthesised 'fn ready(' in source:\n{}", src.source
    );
}

#[test]
fn test_onready_prepended_to_existing_ready() {
    // If the class already declares func _ready(), the @onready assignments must
    // be prepended to that method body — not create a second fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var hp_bar: Node\nfunc _ready():\n    pass\n"
    );
    let ready_count = src.source.matches("fn ready(").count();
    assert_eq!(
        ready_count, 1,
        "expected exactly one fn ready(), got {}:\n{}", ready_count, src.source
    );
    assert!(
        src.source.contains("self.hp_bar"),
        "expected 'self.hp_bar' assignment inside fn ready:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// @onready on primitive types must NOT produce Option<T>
//
// Real-world issue (enemy.gd):
//   `@onready var gravity: int = ProjectSettings.get(...)` was emitted as
//   `pub gravity: Option<i64>` instead of `pub gravity: i64`.
//
// The `Option<Gd<T>>` wrapper is only appropriate for Godot node references
// (where the field cannot be safely constructed before _ready() runs).
// Primitive types (int, float, bool, String) always have a valid default, so
// they must remain plain `i64`, `f64`, `bool`, `GString` regardless of the
// @onready annotation.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_onready_int_field_type_is_plain_i64_not_option() {
    // `@onready var gravity: int = 100` must emit `gravity: i64`, not `Option<i64>`.
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var gravity: int = 100\n"
    );
    assert!(
        !src.source.contains("Option<i64>"),
        "@onready int field must not be Option<i64>:\n{}", src.source
    );
    assert!(
        src.source.contains("gravity: i64"),
        "@onready int field must be plain i64:\n{}", src.source
    );
}

#[test]
fn test_onready_float_field_type_is_plain_f64_not_option() {
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var speed: float = 200.0\n"
    );
    assert!(
        !src.source.contains("Option<f64>"),
        "@onready float field must not be Option<f64>:\n{}", src.source
    );
    assert!(
        src.source.contains("speed: f64"),
        "@onready float field must be plain f64:\n{}", src.source
    );
}

#[test]
fn test_onready_bool_field_type_is_plain_bool_not_option() {
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var active: bool = true\n"
    );
    assert!(
        !src.source.contains("Option<bool>"),
        "@onready bool field must not be Option<bool>:\n{}", src.source
    );
    assert!(
        src.source.contains("active: bool"),
        "@onready bool field must be plain bool:\n{}", src.source
    );
}

#[test]
fn test_onready_node_field_type_is_still_option_gd() {
    // The Option<Gd<T>> wrapper must be preserved for Godot node references.
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var label: Label\n"
    );
    assert!(
        src.source.contains("Option<Gd<Label>>"),
        "@onready node field must remain Option<Gd<Label>>:\n{}", src.source
    );
}

#[test]
fn test_multiple_onready_fields_all_assigned() {
    // Every @onready field must get its own assignment in fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var label: Label\n@onready var timer: Timer\n"
    );
    assert!(
        src.source.contains("self.label"),
        "expected 'self.label' assignment in fn ready:\n{}", src.source
    );
    assert!(
        src.source.contains("self.timer"),
        "expected 'self.timer' assignment in fn ready:\n{}", src.source
    );
}

#[test]
fn test_onready_gd_field_method_call_unwraps_option() {
    // `@onready var anim := $AnimationPlayer as AnimationPlayer` has type Option<Gd<AnimationPlayer>>.
    // Method calls like `anim.play("idle")` must unwrap: `self.anim.as_mut().unwrap().play("idle".into())`.
    // Calling `.play()` directly on `Option<Gd<T>>` is a compile error.
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n\
         @onready var anim := $AnimationPlayer as AnimationPlayer\n\
         func _ready():\n    anim.play(\"idle\")\n"
    );
    assert!(
        src.source.contains("as_mut().unwrap()"),
        "expected 'as_mut().unwrap()' for onready Gd field method call; got:\n{}", src.source
    );
    assert!(
        !src.source.contains("self.anim.play("),
        "must not call .play() directly on Option<Gd<>>; got:\n{}", src.source
    );
}
