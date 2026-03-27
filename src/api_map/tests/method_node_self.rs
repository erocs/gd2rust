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
    assert!(
        result.expression.contains("self.base()"),
        "expected 'self.base()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_node_expression_contains_get_node_as() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "get_node",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("get_node_as"),
        "expected 'get_node_as' in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains("try_get_node_as"),
        "expected 'try_get_node_as' in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains("self.base()"),
        "expected 'self.base()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("has_node"),
        "expected 'has_node' in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains("self.base_mut()"),
        "expected 'self.base_mut()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("add_child"),
        "expected 'add_child' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_add_child_passes_node_by_ref() {
    // JSON param type is Node (a class) → registry fallthrough emits &{0}
    let node_type = InferredType::Class("Node".into());
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "add_child",
        &[node_type],
    ).unwrap();
    assert!(
        result.expression.contains("&{0}"),
        "expected '&{{0}}' (Node arg passed by ref) in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains("self.base_mut()"),
        "expected 'self.base_mut()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("remove_child"),
        "expected 'remove_child' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_queue_free_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "queue_free", &[]).is_some());
}

#[test]
fn test_queue_free_expression_contains_base_mut() {
    let result = RustGdextApiMap.map_method_call(&player(), "queue_free", &[]).unwrap();
    assert!(
        result.expression.contains("self.base_mut()"),
        "expected 'self.base_mut()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("queue_free()"),
        "expected 'queue_free()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_parent_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "get_parent", &[]).is_some());
}

#[test]
fn test_get_parent_expression_contains_base_get_parent() {
    let result = RustGdextApiMap.map_method_call(&player(), "get_parent", &[]).unwrap();
    assert!(
        result.expression.contains("self.base()"),
        "expected 'self.base()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("get_parent()"),
        "expected 'get_parent()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_tree_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "get_tree", &[]).is_some());
}

#[test]
fn test_get_tree_expression_contains_base_get_tree() {
    let result = RustGdextApiMap.map_method_call(&player(), "get_tree", &[]).unwrap();
    assert!(
        result.expression.contains("self.base()"),
        "expected 'self.base()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("get_tree()"),
        "expected 'get_tree()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_viewport_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "get_viewport", &[]).is_some());
}

#[test]
fn test_get_viewport_expression_contains_base_get_viewport() {
    let result = RustGdextApiMap.map_method_call(&player(), "get_viewport", &[]).unwrap();
    assert!(
        result.expression.contains("self.base()"),
        "expected 'self.base()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("get_viewport()"),
        "expected 'get_viewport()' in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains("self.base_mut()"),
        "expected 'self.base_mut()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_emit_signal_expression_contains_emit_signal() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "emit_signal",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("emit_signal"),
        "expected 'emit_signal' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_emit_signal_expression_contains_into_for_signal_name() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "emit_signal",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains(".into()"),
        "expected '.into()' in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains(".into()"),
        "expected '.into()' in:\n{:?}",
        result.expression
    );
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
    assert!(
        result.expression.contains(".to_variant()"),
        "expected '.to_variant()' in:\n{:?}",
        result.expression
    );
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

#[test]
fn test_set_name_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &player(),
        "set_name",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_set_name_expression_uses_base_mut() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "set_name",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("self.base_mut()"),
        "expected 'self.base_mut()' in:\n{:?}", result.expression
    );
}

#[test]
fn test_set_name_expression_contains_set_name() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "set_name",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("set_name"),
        "expected 'set_name' in:\n{:?}", result.expression
    );
}

#[test]
fn test_get_name_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "get_name", &[]).is_some());
}

#[test]
fn test_get_name_expression_uses_base() {
    let result = RustGdextApiMap.map_method_call(&player(), "get_name", &[]).unwrap();
    assert!(
        result.expression.contains("self.base()"),
        "expected 'self.base()' in:\n{:?}", result.expression
    );
}

#[test]
fn test_get_name_expression_contains_get_name() {
    let result = RustGdextApiMap.map_method_call(&player(), "get_name", &[]).unwrap();
    assert!(
        result.expression.contains("get_name"),
        "expected 'get_name' in:\n{:?}", result.expression
    );
}

#[test]
fn test_find_child_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &player(),
        "find_child",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_find_child_expression_contains_find_child() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "find_child",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("find_child"),
        "expected 'find_child' in:\n{:?}", result.expression
    );
}

#[test]
fn test_find_child_expression_contains_into() {
    // JSON param type is String/StringName → registry fallthrough emits .into()
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "find_child",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains(".into()"),
        "expected '.into()' in:\n{:?}", result.expression
    );
}

#[test]
fn test_get_child_count_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "get_child_count", &[]).is_some());
}

#[test]
fn test_get_child_count_expression_contains_get_child_count() {
    let result = RustGdextApiMap.map_method_call(&player(), "get_child_count", &[]).unwrap();
    assert!(
        result.expression.contains("get_child_count"),
        "expected 'get_child_count' in:\n{:?}", result.expression
    );
}

#[test]
fn test_get_child_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &player(),
        "get_child",
        &[InferredType::Int],
    ).is_some());
}

#[test]
fn test_get_child_expression_contains_get_child() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "get_child",
        &[InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("get_child"),
        "expected 'get_child' in:\n{:?}", result.expression
    );
}

#[test]
fn test_is_inside_tree_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "is_inside_tree", &[]).is_some());
}

#[test]
fn test_is_inside_tree_expression_contains_is_inside_tree() {
    let result = RustGdextApiMap.map_method_call(&player(), "is_inside_tree", &[]).unwrap();
    assert!(
        result.expression.contains("is_inside_tree"),
        "expected 'is_inside_tree' in:\n{:?}", result.expression
    );
}

#[test]
fn test_set_process_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &player(),
        "set_process",
        &[InferredType::Bool],
    ).is_some());
}

#[test]
fn test_set_process_expression_contains_set_process() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "set_process",
        &[InferredType::Bool],
    ).unwrap();
    assert!(
        result.expression.contains("set_process"),
        "expected 'set_process' in:\n{:?}", result.expression
    );
}

#[test]
fn test_set_physics_process_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &player(),
        "set_physics_process",
        &[InferredType::Bool],
    ).is_some());
}

#[test]
fn test_set_physics_process_expression_contains_set_physics_process() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "set_physics_process",
        &[InferredType::Bool],
    ).unwrap();
    assert!(
        result.expression.contains("set_physics_process"),
        "expected 'set_physics_process' in:\n{:?}", result.expression
    );
}

// ── Type-driven coercions from registry fallthrough ───────────────────────────

#[test]
fn test_connect_stringname_arg_gets_into() {
    // JSON param[0] type is StringName → registry fallthrough emits .into()
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "connect",
        &[InferredType::GdString, InferredType::Variant],
    ).unwrap();
    assert!(
        result.expression.contains(".into()"),
        "expected '.into()' for StringName arg in:\n{:?}", result.expression
    );
}

#[test]
fn test_disconnect_stringname_arg_gets_into() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "disconnect",
        &[InferredType::GdString, InferredType::Variant],
    ).unwrap();
    assert!(
        result.expression.contains(".into()"),
        "expected '.into()' for StringName arg in:\n{:?}", result.expression
    );
}

#[test]
fn test_rotate_x_casts_to_f32() {
    // JSON param type is float with meta "float" (f32) → registry fallthrough emits as f32
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "rotate_x",
        &[InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains("as f32"),
        "expected 'as f32' cast in:\n{:?}", result.expression
    );
}

#[test]
fn test_rotate_y_casts_to_f32() {
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "rotate_y",
        &[InferredType::Float],
    ).unwrap();
    assert!(
        result.expression.contains("as f32"),
        "expected 'as f32' cast in:\n{:?}", result.expression
    );
}

// ── Property getter resolution ────────────────────────────────────────────────

#[test]
fn test_get_flip_h_maps_to_is_flipped_h() {
    // get_flip_h is not in JSON methods; resolved via property table (getter = is_flipped_h)
    let sprite = InferredType::Class("Sprite2D".into());
    let result = RustGdextApiMap.map_method_call(&sprite, "get_flip_h", &[]).unwrap();
    assert!(
        result.expression.contains("is_flipped_h"),
        "expected 'is_flipped_h' (resolved via property getter) in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_flip_v_maps_to_is_flipped_v() {
    let sprite = InferredType::Class("Sprite2D".into());
    let result = RustGdextApiMap.map_method_call(&sprite, "get_flip_v", &[]).unwrap();
    assert!(
        result.expression.contains("is_flipped_v"),
        "expected 'is_flipped_v' (resolved via property getter) in:\n{:?}",
        result.expression
    );
}

// ── Object-return .unwrap() ───────────────────────────────────────────────────

#[test]
fn test_get_slide_collision_expression_contains_unwrap() {
    // Return type is KinematicCollision2D (a class) → registry fallthrough appends .unwrap()
    let result = RustGdextApiMap.map_method_call(
        &character_body(),
        "get_slide_collision",
        &[InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains(".unwrap()"),
        "expected '.unwrap()' for Option<Gd<T>> return in:\n{:?}", result.expression
    );
}

#[test]
fn test_get_parent_expression_contains_unwrap() {
    // get_parent returns Node (a class) → .unwrap() appended
    let result = RustGdextApiMap.map_method_call(&player(), "get_parent", &[]).unwrap();
    assert!(
        result.expression.contains(".unwrap()"),
        "expected '.unwrap()' for Option<Gd<Node>> return in:\n{:?}", result.expression
    );
}

// ── Vararg via is_vararg ──────────────────────────────────────────────────────

#[test]
fn test_emit_signal_expression_contains_slice_literal() {
    // is_vararg: true → varargs collected into &[...] slice
    let result = RustGdextApiMap.map_method_call(
        &player(),
        "emit_signal",
        &[InferredType::GdString, InferredType::Int],
    ).unwrap();
    assert!(
        result.expression.contains("&["),
        "expected '&[' vararg slice in:\n{:?}", result.expression
    );
}

// ── get_children: no iter_shared at call site ─────────────────────────────────

#[test]
fn test_get_children_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&player(), "get_children", &[]).is_some());
}

#[test]
fn test_get_children_expression_does_not_contain_iter_shared() {
    // .iter_shared() is now added by the for-loop codegen, not the method map
    let result = RustGdextApiMap.map_method_call(&player(), "get_children", &[]).unwrap();
    assert!(
        !result.expression.contains("iter_shared"),
        "unexpected 'iter_shared' in method map (should be in for-loop codegen):\n{:?}",
        result.expression
    );
}
