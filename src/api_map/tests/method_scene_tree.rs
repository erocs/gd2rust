use super::*;

fn scene_tree() -> InferredType {
    InferredType::Class("SceneTree".into())
}

// ── change_scene_to_file ──────────────────────────────────────────────────────

#[test]
fn test_scene_tree_change_scene_to_file_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&scene_tree(), "change_scene_to_file", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_scene_tree_change_scene_to_file_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "change_scene_to_file", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("change_scene_to_file"),
        "expected 'change_scene_to_file' in: {:?}", r.expression
    );
}

#[test]
fn test_scene_tree_change_scene_to_file_passes_path_arg() {
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "change_scene_to_file", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "expected arg placeholder {{0}} in: {:?}", r.expression
    );
}

// ── change_scene_to_packed ────────────────────────────────────────────────────

#[test]
fn test_scene_tree_change_scene_to_packed_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(
                &scene_tree(),
                "change_scene_to_packed",
                &[InferredType::Class("PackedScene".into())]
            )
            .is_some()
    );
}

#[test]
fn test_scene_tree_change_scene_to_packed_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(
            &scene_tree(),
            "change_scene_to_packed",
            &[InferredType::Class("PackedScene".into())],
        )
        .unwrap();
    assert!(
        r.expression.contains("change_scene_to_packed"),
        "expected 'change_scene_to_packed' in: {:?}", r.expression
    );
}

// ── reload_current_scene ──────────────────────────────────────────────────────

#[test]
fn test_scene_tree_reload_current_scene_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&scene_tree(), "reload_current_scene", &[])
            .is_some()
    );
}

#[test]
fn test_scene_tree_reload_current_scene_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "reload_current_scene", &[])
        .unwrap();
    assert!(
        r.expression.contains("reload_current_scene"),
        "expected 'reload_current_scene' in: {:?}", r.expression
    );
}

// ── quit ──────────────────────────────────────────────────────────────────────

#[test]
fn test_scene_tree_quit_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&scene_tree(), "quit", &[])
            .is_some()
    );
}

#[test]
fn test_scene_tree_quit_expression_contains_quit() {
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "quit", &[])
        .unwrap();
    assert!(
        r.expression.contains("quit"),
        "expected 'quit' in: {:?}", r.expression
    );
}

// ── create_tween ──────────────────────────────────────────────────────────────

#[test]
fn test_scene_tree_create_tween_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&scene_tree(), "create_tween", &[])
            .is_some()
    );
}

#[test]
fn test_scene_tree_create_tween_expression_contains_create_tween() {
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "create_tween", &[])
        .unwrap();
    assert!(
        r.expression.contains("create_tween"),
        "expected 'create_tween' in: {:?}", r.expression
    );
}

// ── get_root ──────────────────────────────────────────────────────────────────

#[test]
fn test_scene_tree_get_root_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&scene_tree(), "get_root", &[])
            .is_some()
    );
}

#[test]
fn test_scene_tree_get_root_expression_contains_get_root() {
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "get_root", &[])
        .unwrap();
    assert!(
        r.expression.contains("get_root"),
        "expected 'get_root' in: {:?}", r.expression
    );
}

// ── SceneTree uses self substitution, not node base accessor ──────────────────

#[test]
fn test_scene_tree_methods_use_self_substitution() {
    // SceneTree is not a Node subclass and is not accessed via self.base() —
    // it is a handle obtained via get_tree(). Methods must use {self} placeholder.
    let r = RustGdextApiMap
        .map_method_call(&scene_tree(), "reload_current_scene", &[])
        .unwrap();
    assert!(
        r.expression.contains("{self}"),
        "SceneTree methods must use {{self}} placeholder (not self.base): {:?}",
        r.expression
    );
}

// ── no spurious imports ───────────────────────────────────────────────────────

#[test]
fn test_scene_tree_methods_have_no_required_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("reload_current_scene", &[]),
        ("quit",                  &[]),
        ("create_tween",          &[]),
        ("get_root",              &[]),
    ];
    for (method, args) in methods {
        let r = RustGdextApiMap
            .map_method_call(&scene_tree(), method, args)
            .unwrap_or_else(|| panic!("{method} must be mapped for SceneTree"));
        assert!(r.required_imports.is_empty(), "{method} should have no imports");
    }
}
