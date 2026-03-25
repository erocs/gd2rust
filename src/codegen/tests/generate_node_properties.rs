use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Node property access: bare inherited properties → base()/base_mut() calls
// ─────────────────────────────────────────────────────────────────────────────

// G3: SceneTree properties
// `get_tree().paused` → `get_tree().unwrap().is_paused()`
// `get_tree().root`   → `get_tree().unwrap().get_root()`

#[test]
fn test_get_tree_paused_becomes_is_paused() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var p = get_tree().paused\n"
    );
    assert!(
        src.source.contains("is_paused()"),
        "get_tree().paused must become .is_paused(); got:\n{}", src.source
    );
}

#[test]
fn test_get_tree_root_becomes_get_root_unwrap() {
    // gdext get_root() returns Option<Gd<Window>> — unwrap() is needed
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var r = get_tree().root\n"
    );
    assert!(
        src.source.contains("get_root().unwrap()"),
        "get_tree().root must become .get_root().unwrap(); got:\n{}", src.source
    );
}

#[test]
fn test_set_get_tree_paused_becomes_set_pause() {
    // gdext SceneTree method is set_pause(), not set_paused()
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    get_tree().paused = true\n"
    );
    assert!(
        src.source.contains("set_pause("),
        "assigning get_tree().paused must become .set_pause(...); got:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// G1 extended: Label.text and other non-spatial inherited properties
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_text_assign_on_label_routes_through_set_text() {
    let src = full_pipeline(
        "extends Label\nfunc _ready():\n    text = \"hello\"\n"
    );
    assert!(
        src.source.contains("set_text("),
        "assigning 'text' on Label must become set_text(); got:\n{}", src.source
    );
    // Must use block form to avoid self-borrow conflict and convert String to &str
    assert!(
        src.source.contains("as_str()"),
        "text setter must use .as_str() for GString compat; got:\n{}", src.source
    );
}

#[test]
fn test_text_read_on_label_routes_through_get_text() {
    let src = full_pipeline(
        "extends Label\nfunc _ready():\n    var t = text\n"
    );
    assert!(
        src.source.contains("get_text()"),
        "reading 'text' on Label must become get_text(); got:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// G1: Inherited base-class properties accessed as bare names on self
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_velocity_read_on_character_body_2d_routes_through_base() {
    // `velocity` is a CharacterBody2D property; bare read → self.base().get_velocity()
    let src = full_pipeline(
        "extends CharacterBody2D\nfunc _physics_process(delta: float):\n    var v = velocity\n"
    );
    assert!(
        src.source.contains("get_velocity()"),
        "bare 'velocity' read must become get_velocity(); got:\n{}", src.source
    );
}

#[test]
fn test_velocity_assign_on_character_body_2d_routes_through_base_mut() {
    // Assigning to `velocity` must emit set_velocity(...)
    let src = full_pipeline(
        "extends CharacterBody2D\nfunc _physics_process(delta: float):\n    velocity = Vector2.ZERO\n"
    );
    assert!(
        src.source.contains("set_velocity("),
        "assigning 'velocity' must become set_velocity(...); got:\n{}", src.source
    );
}

#[test]
fn test_position_read_on_node2d_routes_through_base() {
    let src = full_pipeline(
        "extends Node2D\nfunc _ready():\n    var p = position\n"
    );
    assert!(
        src.source.contains("get_position()"),
        "bare 'position' read on Node2D must become get_position(); got:\n{}", src.source
    );
}

#[test]
fn test_rotation_read_on_node2d_routes_through_base() {
    let src = full_pipeline(
        "extends Node2D\nfunc _ready():\n    var r = rotation\n"
    );
    assert!(
        src.source.contains("get_rotation()"),
        "bare 'rotation' read on Node2D must become get_rotation(); got:\n{}", src.source
    );
}

#[test]
fn test_global_position_read_routes_through_base() {
    let src = full_pipeline(
        "extends Node2D\nfunc _ready():\n    var gp = global_position\n"
    );
    assert!(
        src.source.contains("get_global_position()"),
        "bare 'global_position' read must become get_global_position(); got:\n{}", src.source
    );
}

#[test]
fn test_position_aug_assign_expands_to_getter_plus_setter() {
    // `position += v` must become `self.base_mut().set_position(self.base().get_position() + v)`
    let src = full_pipeline(
        "extends Node2D\nfunc _process(delta: float):\n    position += Vector2.ONE\n"
    );
    assert!(
        src.source.contains("set_position(") && src.source.contains("get_position()"),
        "position += must expand to get_position() + set_position(); got:\n{}", src.source
    );
    assert!(
        !src.source.contains("get_position() +="),
        "position += must not generate lvalue getter:\n{}", src.source
    );
}

#[test]
fn test_node_property_not_confused_with_user_field() {
    // When the user declares their own field named 'position', it takes precedence.
    let src = full_pipeline(
        "extends Node2D\nvar position: float = 0.0\nfunc _ready():\n    var p = position\n"
    );
    // user-declared 'position' field → self.position, not get_position()
    assert!(
        src.source.contains("self.position"),
        "user-declared field 'position' must remain self.position, not get_position():\n{}", src.source
    );
}
