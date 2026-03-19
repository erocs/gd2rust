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
