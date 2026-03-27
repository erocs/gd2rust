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

#[test]
fn test_animation_player_play_uses_play_ex_builder() {
    // gdext 0.4.x: AnimationPlayer::play() takes no required args.
    // Named animation must use play_ex().name(StringName::from(arg)).done().
    let r = RustGdextApiMap.map_method_call(
        &anim_player(),
        "play",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        r.expression.contains("play_ex"),
        "expected 'play_ex' builder pattern; got: {:?}", r.expression
    );
    assert!(
        r.expression.contains("name("),
        "expected '.name(' in play expression; got: {:?}", r.expression
    );
    assert!(
        r.expression.contains("StringName::from("),
        "expected 'StringName::from(' for GdString→StringName conversion; got: {:?}", r.expression
    );
    assert!(
        r.expression.contains(".done()"),
        "expected '.done()' to complete the builder; got: {:?}", r.expression
    );
}

#[test]
fn test_animation_player_play_stringname_arg_uses_play_ex_builder() {
    // StringName arg uses play_ex() but passes {0} directly (no StringName::from wrapper,
    // since &StringName already satisfies AsArg<StringName>).
    let r = RustGdextApiMap.map_method_call(
        &anim_player(),
        "play",
        &[InferredType::StringName],
    ).unwrap();
    assert!(
        r.expression.contains("play_ex"),
        "expected 'play_ex' builder for StringName arg; got: {:?}", r.expression
    );
    assert!(
        !r.expression.contains("StringName::from("),
        "StringName arg must NOT be wrapped in StringName::from(); got: {:?}", r.expression
    );
}

#[test]
fn test_animation_player_play_gdstring_arg_uses_stringname_from() {
    // GdString arg needs explicit StringName::from() since &GString doesn't impl AsArg<StringName>.
    let r = RustGdextApiMap.map_method_call(
        &anim_player(),
        "play",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        r.expression.contains("StringName::from("),
        "GdString arg must be wrapped in StringName::from(); got: {:?}", r.expression
    );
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

#[test]
fn test_animation_player_seek_only_one_required_arg() {
    // gdext 0.4.x: AnimationPlayer::seek(seconds: f64) takes one required arg.
    // The old mapping erroneously added a second `false` arg; must not appear.
    let r = RustGdextApiMap.map_method_call(
        &anim_player(),
        "seek",
        &[InferredType::Float],
    ).unwrap();
    assert!(
        !r.expression.contains(", false"),
        "seek must not append a spurious `false` arg; got: {:?}", r.expression
    );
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
