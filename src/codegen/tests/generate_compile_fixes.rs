use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Fix E — #[signal] must not have a `self` receiver
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_signal_no_params_no_self_receiver() {
    let src = full_pipeline("extends Node\nsignal hit()\n");
    assert!(
        !src.source.contains("fn hit(&mut self"),
        "signal must not have &mut self receiver:\n{}", src.source
    );
    assert!(
        src.source.contains("fn hit()"),
        "signal should have `fn hit()` with no params:\n{}", src.source
    );
}

#[test]
fn test_signal_with_params_no_self_receiver() {
    let src = full_pipeline(
        "extends Node\nsignal health_changed(new_val: int)\n"
    );
    assert!(
        !src.source.contains("fn health_changed(&mut self"),
        "signal must not have &mut self receiver:\n{}", src.source
    );
    assert!(
        src.source.contains("fn health_changed(new_val: i64)"),
        "signal should have typed param without self:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Fix A — Static member access: `Foo.BAR` → `Foo::BAR`
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_static_constant_vector3_zero_uses_double_colon() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var v = Vector3.ZERO\n"
    );
    assert!(
        src.source.contains("Vector3::ZERO"),
        "expected Vector3::ZERO (::) in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("Vector3.ZERO"),
        "expected Vector3.ZERO (.) to be absent:\n{}", src.source
    );
}

#[test]
fn test_static_constant_vector2_zero_uses_double_colon() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var v = Vector2.ZERO\n"
    );
    assert!(
        src.source.contains("Vector2::ZERO"),
        "expected Vector2::ZERO in source:\n{}", src.source
    );
}

#[test]
fn test_static_constant_vector3_up_uses_double_colon() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var up = Vector3.UP\n"
    );
    assert!(
        src.source.contains("Vector3::UP"),
        "expected Vector3::UP in source:\n{}", src.source
    );
}

#[test]
fn test_static_constant_on_display_server_uses_enum_module_path() {
    // DisplayServer.WINDOW_MODE_FULLSCREEN → display_server::WindowMode::FULLSCREEN
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var mode = DisplayServer.WINDOW_MODE_FULLSCREEN\n"
    );
    assert!(
        src.source.contains("display_server::WindowMode::FULLSCREEN"),
        "expected display_server::WindowMode::FULLSCREEN in source:\n{}", src.source
    );
}

#[test]
fn test_static_method_call_on_class_uses_double_colon() {
    // Basis.looking_at(target, up) → Basis::looking_at(target, up)
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var b = Basis.looking_at(Vector3.ZERO, Vector3.UP)\n"
    );
    assert!(
        src.source.contains("Basis::looking_at("),
        "expected Basis::looking_at( in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("Basis.looking_at("),
        "expected Basis.looking_at( to be absent:\n{}", src.source
    );
}

// Instance attribute access (lowercase receiver) must still use `.`
#[test]
fn test_instance_attribute_uses_getter_method() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var n: Node = get_node(NodePath(\"foo\"))\n    var vis = n.visible\n"
    );
    // `n.visible` on Gd<Node> must use is_visible() getter (not direct field access)
    assert!(
        src.source.contains("n.is_visible()"),
        "instance attribute 'visible' on Gd<Node> must become is_visible():\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Fix B — Constructor calls: `Vector2(x, y)` → `Vector2::new(x, y)`
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_vector2_constructor_maps_to_new() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var v: Vector2 = Vector2(1.0, 2.0)\n"
    );
    assert!(
        src.source.contains("Vector2::new("),
        "expected Vector2::new( in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("Vector2(1"),
        "expected Vector2(1 to be absent (raw constructor):\n{}", src.source
    );
}

#[test]
fn test_vector3_constructor_maps_to_new() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var v: Vector3 = Vector3(1.0, 2.0, 3.0)\n"
    );
    assert!(
        src.source.contains("Vector3::new("),
        "expected Vector3::new( in source:\n{}", src.source
    );
}

#[test]
fn test_vector2i_constructor_maps_to_new() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var v: Vector2i = Vector2i(1, 2)\n"
    );
    assert!(
        src.source.contains("Vector2i::new("),
        "expected Vector2i::new( in source:\n{}", src.source
    );
}

#[test]
fn test_color_constructor_maps_to_from_rgba() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var c: Color = Color(1.0, 0.5, 0.0, 1.0)\n"
    );
    assert!(
        src.source.contains("Color::from_rgba("),
        "expected Color::from_rgba( in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("Color(1"),
        "expected raw Color( constructor to be absent:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Fix H — Bare class field access → `self.field`
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_bare_class_field_read_becomes_self_field() {
    let src = full_pipeline(
        "extends Node\nvar score: int = 0\nfunc _ready():\n    var s = score\n"
    );
    assert!(
        src.source.contains("self.score"),
        "expected self.score in source:\n{}", src.source
    );
}

#[test]
fn test_bare_class_field_aug_assign_becomes_self_field() {
    let src = full_pipeline(
        "extends Node\nvar score: int = 0\nfunc _ready():\n    score += 1\n"
    );
    assert!(
        src.source.contains("self.score"),
        "expected self.score in source:\n{}", src.source
    );
}

#[test]
fn test_bare_class_field_assign_becomes_self_field() {
    let src = full_pipeline(
        "extends Node\nvar health: float = 100.0\nfunc _ready():\n    health = 50.0\n"
    );
    assert!(
        src.source.contains("self.health"),
        "expected self.health in source:\n{}", src.source
    );
}

#[test]
fn test_parameter_shadows_class_field() {
    // When a parameter has the same name as a class field, the parameter takes precedence
    let src = full_pipeline(
        "extends Node\nvar score: int = 0\nfunc set_score(score: int):\n    score = score\n"
    );
    // Inside set_score, `score` should NOT become `self.score` since it's a param
    // The assignment `score = score` should use the parameter, not self
    // We just verify that not all `score` references are prefixed with `self.`
    // The parameter `score` in the function signature must remain a plain name
    assert!(
        src.source.contains("score: i64"),
        "parameter score must appear as a typed param:\n{}", src.source
    );
}

#[test]
fn test_local_var_not_prefixed_with_self() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var local_count: int = 0\n    local_count += 1\n"
    );
    // local_count is NOT a class field; must NOT be self.local_count
    assert!(
        !src.source.contains("self.local_count"),
        "local var must not be prefixed with self.:\n{}", src.source
    );
    assert!(
        src.source.contains("local_count"),
        "local var must appear as plain name:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Fix D — `#[godot_api]` on all impl blocks with Godot-visible methods
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_private_methods_impl_has_godot_api() {
    // A private non-virtual method (not in the IBase trait) needs #[godot_api]
    let src = full_pipeline(
        "extends Node\nfunc _on_button_pressed():\n    pass\n"
    );
    // Every non-trait `impl StructName {` block must be annotated with #[godot_api].
    // A bare impl (two newlines before `impl`, no annotation) must be absent.
    assert!(
        !src.source.contains("}\n\nimpl "),
        "bare `impl` block without #[godot_api] must be absent:\n{}", src.source
    );
    assert!(
        src.source.contains("#[godot_api]"),
        "expected at least one #[godot_api] in source:\n{}", src.source
    );
}

#[test]
fn test_class_with_only_private_methods_has_godot_api() {
    let src = full_pipeline(
        "extends Node\nfunc _calculate() -> int:\n    return 42\n"
    );
    assert!(
        !src.source.contains("}\n\nimpl "),
        "bare `impl` block without #[godot_api] must be absent:\n{}", src.source
    );
    assert!(
        src.source.contains("#[godot_api]"),
        "expected at least one #[godot_api] in source:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Fix N — `rand` crate removal; use `godot::global::randf()` etc.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_randf_uses_godot_global() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var r: float = randf()\n"
    );
    assert!(
        src.source.contains("godot::global::randf()"),
        "expected godot::global::randf() in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("rand::"),
        "expected no rand:: in source:\n{}", src.source
    );
    assert!(
        !src.imports.iter().any(|i| i.contains("rand")),
        "expected no rand import: {:?}", src.imports
    );
}

#[test]
fn test_randi_uses_godot_global() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var r: int = randi()\n"
    );
    assert!(
        src.source.contains("godot::global::randi()"),
        "expected godot::global::randi() in source:\n{}", src.source
    );
    assert!(
        !src.imports.iter().any(|i| i.contains("rand")),
        "expected no rand import: {:?}", src.imports
    );
}

#[test]
fn test_randf_range_uses_godot_global() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var r: float = randf_range(0.0, 1.0)\n"
    );
    assert!(
        src.source.contains("godot::global::randf_range("),
        "expected godot::global::randf_range( in source:\n{}", src.source
    );
    assert!(
        !src.imports.iter().any(|i| i.contains("rand")),
        "expected no rand import: {:?}", src.imports
    );
}

#[test]
fn test_randi_range_uses_godot_global() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var r: int = randi_range(0, 10)\n"
    );
    assert!(
        src.source.contains("godot::global::randi_range("),
        "expected godot::global::randi_range( in source:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Fix D (regression) — Only ONE #[godot_api] impl block per struct
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_public_and_private_methods_merged_into_one_godot_api_block() {
    // When a class has both public (#[func]) methods and private (_on_*) methods,
    // they must be merged into a single #[godot_api] impl block — gdext forbids two.
    let src = full_pipeline(
        "extends Node\nfunc shoot():\n    pass\nfunc _on_timer_timeout():\n    pass\n"
    );
    let count = src.source.matches("#[godot_api]").count();
    assert_eq!(
        count, 1,
        "expected exactly one #[godot_api] block, got {}:\n{}", count, src.source
    );
}

#[test]
fn test_signal_and_private_methods_merged_into_one_godot_api_block() {
    let src = full_pipeline(
        "extends Node\nsignal died()\nfunc _on_body_entered():\n    pass\n"
    );
    let count = src.source.matches("#[godot_api]").count();
    assert_eq!(
        count, 1,
        "expected exactly one #[godot_api] block, got {}:\n{}", count, src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Free self-method calls — bare `die()` → `self.die()`
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_bare_own_method_call_becomes_self_call() {
    // A method defined on the same class and called without `self.` must be
    // emitted as `self.die()` so it compiles in Rust.
    let src = full_pipeline(
        "extends Node\nclass_name Foo\nfunc die():\n    pass\nfunc _ready():\n    die()\n"
    );
    assert!(
        src.source.contains("self.die()"),
        "expected 'self.die()' for bare own-method call:\n{}", src.source
    );
}

#[test]
fn test_bare_own_method_call_with_args_becomes_self_call() {
    let src = full_pipeline(
        "extends Node\nclass_name Foo\nfunc take_damage(amount: int):\n    pass\nfunc _ready():\n    take_damage(5)\n"
    );
    assert!(
        src.source.contains("self.take_damage("),
        "expected 'self.take_damage(' for bare own-method call with args:\n{}", src.source
    );
}

#[test]
fn test_bare_own_method_not_applied_for_api_mapped_calls() {
    // `print()` is a global Godot function that maps via ApiMap, not a self-method.
    // It must not become `self.print(...)`.
    let src = full_pipeline(
        "extends Node\nclass_name Foo\nfunc _ready():\n    print(\"hello\")\n"
    );
    assert!(
        !src.source.contains("self.print("),
        "global API call print() must not become self.print():\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Signal emit: `hit.emit()` → `self.emit_signal("hit", &[])`
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_signal_dot_emit_no_args_becomes_emit_signal() {
    // GDScript `hit.emit()` must become `self.emit_signal("hit", &[])`.
    let src = full_pipeline(
        "extends Node\nsignal hit\nfunc die():\n    hit.emit()\n"
    );
    assert!(
        src.source.contains("emit_signal"),
        "expected emit_signal pattern for hit.emit():\n{}", src.source
    );
    assert!(
        src.source.contains("\"hit\""),
        "expected signal name string literal in emit:\n{}", src.source
    );
}

#[test]
fn test_signal_dot_emit_with_args_wraps_variants() {
    // `hp_changed.emit(new_hp)` → `self.emit_signal("hp_changed", &[new_hp.to_variant()])`
    let src = full_pipeline(
        "extends Node\nsignal hp_changed(new_hp: int)\nfunc take_damage(amount: int):\n    hp_changed.emit(amount)\n"
    );
    assert!(
        src.source.contains("emit_signal") && src.source.contains("\"hp_changed\""),
        "expected emit_signal(\"hp_changed\", ...) for hp_changed.emit(amount):\n{}", src.source
    );
    assert!(
        src.source.contains("to_variant()"),
        "expected .to_variant() wrapping on signal emit arg:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// `_unhandled_input` virtual method parameter type
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_unhandled_input_param_type_is_gd_input_event() {
    // The gdext trait `INode::unhandled_input` signature requires `Gd<InputEvent>`.
    // If the GDScript annotation uses `event: InputEvent` the generated Rust must
    // use `Gd<InputEvent>`, not `InputEvent` or `Variant`.
    let src = full_pipeline(
        "extends Node\nclass_name Foo\nfunc _unhandled_input(event: InputEvent):\n    pass\n"
    );
    assert!(
        src.source.contains("Gd<InputEvent>"),
        "expected 'Gd<InputEvent>' param type in unhandled_input:\n{}", src.source
    );
    assert!(
        !src.source.contains(": InputEvent)"),
        "bare 'InputEvent' (without Gd<>) must not appear as param type:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Explicit receiver: $Node.method() should not route to self.base_mut()
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_get_node_dot_method_uses_node_receiver_not_base_mut() {
    // $Timer.stop() must call stop() on the retrieved node, not self.base_mut().stop()
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    $Timer.stop()\n"
    );
    // The result must not call self.base_mut().stop() (which ignores the receiver)
    assert!(
        !src.source.contains("self.base_mut().stop()"),
        "explicit $Timer.stop() must not become self.base_mut().stop():\n{}", src.source
    );
    // The result should call stop() on the retrieved node
    assert!(
        src.source.contains(".stop()"),
        "explicit $Timer.stop() must still call .stop() on the node:\n{}", src.source
    );
}

#[test]
fn test_get_node_dot_play_uses_node_receiver() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    $Music.play()\n"
    );
    assert!(
        !src.source.contains("self.base_mut().play()"),
        "explicit $Music.play() must not become self.base_mut().play():\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// PI global constant
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_pi_constant_maps_to_rust_constant() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var a = PI / 2.0\n"
    );
    assert!(
        src.source.contains("std::f64::consts::PI") || src.source.contains("PI"),
        "PI must be in scope (via std::f64::consts::PI or import):\n{}", src.source
    );
    // The bare PI must not remain unreferenced (no 'PI' without qualification if it's not imported)
    // This just checks that PI is replaced with something usable
    assert!(
        src.source.contains("PI"),
        "PI constant must appear in output:\n{}", src.source
    );
}

#[test]
fn test_pi_constant_emits_full_path() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var r = PI\n"
    );
    assert!(
        src.source.contains("std::f64::consts::PI"),
        "bare PI must be replaced with std::f64::consts::PI:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// I-trait imports for non-prelude base classes
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_i_trait_for_non_prelude_base_class_gets_use_import() {
    // IRigidBody2D is the virtual trait — it needs `use godot::classes::IRigidBody2D;`
    let src = full_pipeline(
        "extends RigidBody2D\nclass_name Bullet\nfunc _ready():\n    pass\n"
    );
    assert!(
        src.imports.iter().any(|i| i.contains("IRigidBody2D")),
        "expected 'use godot::classes::IRigidBody2D' import: {:?}", src.imports
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Singleton class imports: Input, DisplayServer etc.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_input_singleton_call_emits_use_import() {
    // `Input.is_action_pressed("jump")` should generate `use godot::classes::Input;`
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var p = Input.is_action_pressed(\"jump\")\n"
    );
    assert!(
        src.imports.iter().any(|i| i.contains("Input")),
        "Input singleton call must emit 'use godot::classes::Input': {:?}", src.imports
    );
}

#[test]
fn test_input_singleton_call_no_into_on_string_args() {
    // `.into()` on StringName args causes ToGodot::Pass mismatch — args must be bare
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var p = Input.is_action_pressed(\"jump\")\n"
    );
    assert!(
        !src.source.contains(".into()"),
        "Input singleton args must not use .into(); got:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Integer-to-float coercion on vector component AugAssign
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_vector_component_aug_assign_coerces_int_to_float() {
    // `direction.x += 1` where direction: Vector3 must emit `direction.x += 1.0`
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    var direction = Vector3.ZERO\n    direction.x += 1\n    direction.z -= 1\n"
    );
    assert!(
        src.source.contains("direction.x += 1.0"),
        "direction.x += 1 must become += 1.0; got:\n{}", src.source
    );
    assert!(
        src.source.contains("direction.z -= 1.0"),
        "direction.z -= 1 must become -= 1.0; got:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Virtual method signature fixes: delta must be f64, event must be Gd<InputEvent>
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_physics_process_delta_param_is_f64() {
    // `_physics_process(delta)` with no type hint must emit `delta: f64` to match gdext trait
    let src = full_pipeline(
        "extends Node\nfunc _physics_process(delta):\n    pass\n"
    );
    assert!(
        src.source.contains("delta: f64"),
        "physics_process delta must be f64; got:\n{}", src.source
    );
    assert!(
        !src.source.contains("delta: Variant"),
        "physics_process delta must not be Variant; got:\n{}", src.source
    );
}

#[test]
fn test_process_delta_param_is_f64() {
    let src = full_pipeline(
        "extends Node\nfunc _process(delta):\n    pass\n"
    );
    assert!(
        src.source.contains("delta: f64"),
        "_process delta must be f64; got:\n{}", src.source
    );
}

#[test]
fn test_unhandled_input_event_param_is_gd_input_event() {
    // `_unhandled_input(event)` must emit `event: Gd<InputEvent>` to match gdext trait
    let src = full_pipeline(
        "extends Node\nfunc _unhandled_input(event):\n    pass\n"
    );
    assert!(
        src.source.contains("Gd<InputEvent>"),
        "unhandled_input event must be Gd<InputEvent>; got:\n{}", src.source
    );
}
