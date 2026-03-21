use super::*;

fn anim_player() -> InferredType {
    InferredType::Class("AnimationPlayer".into())
}

// ── AnimationPlayer::play ────────────────────────────────────────────────────

#[test]
fn test_animation_player_play_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &anim_player(),
        "play",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_animation_player_play_expression_contains_play() {
    let r = RustGdextApiMap.map_method_call(
        &anim_player(),
        "play",
        &[InferredType::GdString],
    ).unwrap();
    assert!(r.expression.contains("play"), "expected 'play' in: {:?}", r.expression);
}

// ── AnimationPlayer::stop ────────────────────────────────────────────────────

#[test]
fn test_animation_player_stop_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&anim_player(), "stop", &[]).is_some());
}

#[test]
fn test_animation_player_stop_expression_contains_stop() {
    let r = RustGdextApiMap.map_method_call(&anim_player(), "stop", &[]).unwrap();
    assert!(r.expression.contains("stop"), "expected 'stop' in: {:?}", r.expression);
}

// ── AnimationPlayer::seek ────────────────────────────────────────────────────

#[test]
fn test_animation_player_seek_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &anim_player(),
        "seek",
        &[InferredType::Float],
    ).is_some());
}

#[test]
fn test_animation_player_seek_expression_contains_seek() {
    let r = RustGdextApiMap.map_method_call(
        &anim_player(),
        "seek",
        &[InferredType::Float],
    ).unwrap();
    assert!(r.expression.contains("seek"), "expected 'seek' in: {:?}", r.expression);
}

// ── AnimationPlayer::is_playing ──────────────────────────────────────────────

#[test]
fn test_animation_player_is_playing_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&anim_player(), "is_playing", &[]).is_some());
}

#[test]
fn test_animation_player_is_playing_expression_contains_is_playing() {
    let r = RustGdextApiMap.map_method_call(&anim_player(), "is_playing", &[]).unwrap();
    assert!(r.expression.contains("is_playing"), "expected 'is_playing' in: {:?}", r.expression);
}

// ── AnimationPlayer::get_current_animation ───────────────────────────────────

#[test]
fn test_animation_player_get_current_animation_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&anim_player(), "get_current_animation", &[]).is_some());
}

#[test]
fn test_animation_player_get_current_animation_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&anim_player(), "get_current_animation", &[]).unwrap();
    assert!(
        r.expression.contains("get_current_animation"),
        "expected 'get_current_animation' in: {:?}", r.expression
    );
}
