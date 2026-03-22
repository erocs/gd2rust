use super::*;

fn sprite2d() -> InferredType {
    InferredType::Class("Sprite2D".into())
}

fn animated_sprite2d() -> InferredType {
    InferredType::Class("AnimatedSprite2D".into())
}

// ── set_texture ───────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_set_texture_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&sprite2d(), "set_texture", &[InferredType::Variant])
            .is_some()
    );
}

#[test]
fn test_sprite2d_set_texture_expression_contains_set_texture() {
    let r = RustGdextApiMap
        .map_method_call(&sprite2d(), "set_texture", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("set_texture"),
        "expected 'set_texture' in: {:?}", r.expression
    );
}

#[test]
fn test_sprite2d_set_texture_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&sprite2d(), "set_texture", &[InferredType::Variant])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_texture must use self.base_mut(): {:?}", r.expression
    );
}

// ── get_texture ───────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_get_texture_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&sprite2d(), "get_texture", &[]).is_some());
}

#[test]
fn test_sprite2d_get_texture_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&sprite2d(), "get_texture", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_texture must use self.base(): {:?}", r.expression
    );
}

// ── set_frame ─────────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_set_frame_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&sprite2d(), "set_frame", &[InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_sprite2d_set_frame_expression_contains_set_frame() {
    let r = RustGdextApiMap
        .map_method_call(&sprite2d(), "set_frame", &[InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("set_frame"),
        "expected 'set_frame' in: {:?}", r.expression
    );
}

// ── get_frame ─────────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_get_frame_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&sprite2d(), "get_frame", &[]).is_some());
}

#[test]
fn test_sprite2d_get_frame_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&sprite2d(), "get_frame", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_frame must use self.base(): {:?}", r.expression
    );
}

// ── set_flip_h ────────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_set_flip_h_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&sprite2d(), "set_flip_h", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_sprite2d_set_flip_h_expression_contains_set_flip_h() {
    let r = RustGdextApiMap
        .map_method_call(&sprite2d(), "set_flip_h", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("set_flip_h"),
        "expected 'set_flip_h' in: {:?}", r.expression
    );
}

// ── get_flip_h ────────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_get_flip_h_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&sprite2d(), "get_flip_h", &[]).is_some());
}

#[test]
fn test_sprite2d_get_flip_h_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&sprite2d(), "get_flip_h", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_flip_h must use self.base(): {:?}", r.expression
    );
}

// ── set_flip_v ────────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_set_flip_v_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&sprite2d(), "set_flip_v", &[InferredType::Bool])
            .is_some()
    );
}

#[test]
fn test_sprite2d_set_flip_v_expression_contains_set_flip_v() {
    let r = RustGdextApiMap
        .map_method_call(&sprite2d(), "set_flip_v", &[InferredType::Bool])
        .unwrap();
    assert!(
        r.expression.contains("set_flip_v"),
        "expected 'set_flip_v' in: {:?}", r.expression
    );
}

// ── get_flip_v ────────────────────────────────────────────────────────────────

#[test]
fn test_sprite2d_get_flip_v_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&sprite2d(), "get_flip_v", &[]).is_some());
}

#[test]
fn test_sprite2d_get_flip_v_uses_immutable_base() {
    let r = RustGdextApiMap.map_method_call(&sprite2d(), "get_flip_v", &[]).unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_flip_v must use self.base(): {:?}", r.expression
    );
}

// ── AnimatedSprite2D: set_animation ──────────────────────────────────────────

#[test]
fn test_animated_sprite2d_set_animation_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&animated_sprite2d(), "set_animation", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_animated_sprite2d_set_animation_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&animated_sprite2d(), "set_animation", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "set_animation must use self.base_mut(): {:?}", r.expression
    );
}

// ── AnimatedSprite2D: get_animation ──────────────────────────────────────────

#[test]
fn test_animated_sprite2d_get_animation_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&animated_sprite2d(), "get_animation", &[])
            .is_some()
    );
}

#[test]
fn test_animated_sprite2d_get_animation_uses_immutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&animated_sprite2d(), "get_animation", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base()") && !r.expression.contains("self.base_mut()"),
        "get_animation must use self.base(): {:?}", r.expression
    );
}

// ── AnimatedSprite2D: play ────────────────────────────────────────────────────

#[test]
fn test_animated_sprite2d_play_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&animated_sprite2d(), "play", &[])
            .is_some()
    );
}

#[test]
fn test_animated_sprite2d_play_uses_mutable_base() {
    let r = RustGdextApiMap
        .map_method_call(&animated_sprite2d(), "play", &[])
        .unwrap();
    assert!(
        r.expression.contains("self.base_mut()"),
        "AnimatedSprite2D.play must use self.base_mut(): {:?}", r.expression
    );
}

// ── AnimatedSprite2D: stop ────────────────────────────────────────────────────

#[test]
fn test_animated_sprite2d_stop_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&animated_sprite2d(), "stop", &[])
            .is_some()
    );
}
