use super::*;

fn audio_player() -> InferredType {
    InferredType::Class("AudioStreamPlayer".into())
}

fn audio_player2d() -> InferredType {
    InferredType::Class("AudioStreamPlayer2D".into())
}

fn audio_player3d() -> InferredType {
    InferredType::Class("AudioStreamPlayer3D".into())
}

fn float_ty() -> InferredType { InferredType::Float }

// ── play ──────────────────────────────────────────────────────────────────────

#[test]
fn test_audio_player_play_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player(), "play", &[]).is_some());
}

#[test]
fn test_audio_player_play_expression_contains_play() {
    let r = RustGdextApiMap.map_method_call(&audio_player(), "play", &[]).unwrap();
    assert!(
        r.expression.contains("play"),
        "expected 'play' in: {:?}", r.expression
    );
}

#[test]
fn test_audio_player_play_expression_contains_self_substitution() {
    let r = RustGdextApiMap.map_method_call(&audio_player(), "play", &[]).unwrap();
    assert!(
        r.expression.contains("{self}") || r.expression.contains("self.base"),
        "expected self substitution in: {:?}", r.expression
    );
}

// ── stop ──────────────────────────────────────────────────────────────────────

#[test]
fn test_audio_player_stop_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player(), "stop", &[]).is_some());
}

#[test]
fn test_audio_player_stop_expression_contains_stop() {
    let r = RustGdextApiMap.map_method_call(&audio_player(), "stop", &[]).unwrap();
    assert!(
        r.expression.contains("stop"),
        "expected 'stop' in: {:?}", r.expression
    );
}

// ── is_playing ────────────────────────────────────────────────────────────────

#[test]
fn test_audio_player_is_playing_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player(), "is_playing", &[]).is_some());
}

#[test]
fn test_audio_player_is_playing_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&audio_player(), "is_playing", &[]).unwrap();
    assert!(
        r.expression.contains("is_playing"),
        "expected 'is_playing' in: {:?}", r.expression
    );
}

// ── set_volume_db ─────────────────────────────────────────────────────────────

#[test]
fn test_audio_player_set_volume_db_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&audio_player(), "set_volume_db", &[float_ty()])
            .is_some()
    );
}

#[test]
fn test_audio_player_set_volume_db_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&audio_player(), "set_volume_db", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("set_volume_db"),
        "expected 'set_volume_db' in: {:?}", r.expression
    );
}

#[test]
fn test_audio_player_set_volume_db_passes_arg() {
    let r = RustGdextApiMap
        .map_method_call(&audio_player(), "set_volume_db", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("{0}"),
        "expected arg placeholder {{0}} in: {:?}", r.expression
    );
}

// ── get_volume_db ─────────────────────────────────────────────────────────────

#[test]
fn test_audio_player_get_volume_db_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player(), "get_volume_db", &[]).is_some());
}

#[test]
fn test_audio_player_get_volume_db_expression_contains_method() {
    let r = RustGdextApiMap.map_method_call(&audio_player(), "get_volume_db", &[]).unwrap();
    assert!(
        r.expression.contains("get_volume_db"),
        "expected 'get_volume_db' in: {:?}", r.expression
    );
}

// ── set_pitch_scale ───────────────────────────────────────────────────────────

#[test]
fn test_audio_player_set_pitch_scale_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&audio_player(), "set_pitch_scale", &[float_ty()])
            .is_some()
    );
}

#[test]
fn test_audio_player_set_pitch_scale_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(&audio_player(), "set_pitch_scale", &[float_ty()])
        .unwrap();
    assert!(
        r.expression.contains("set_pitch_scale"),
        "expected 'set_pitch_scale' in: {:?}", r.expression
    );
}

// ── set_stream ────────────────────────────────────────────────────────────────

#[test]
fn test_audio_player_set_stream_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(
                &audio_player(),
                "set_stream",
                &[InferredType::Class("AudioStream".into())]
            )
            .is_some()
    );
}

#[test]
fn test_audio_player_set_stream_expression_contains_method() {
    let r = RustGdextApiMap
        .map_method_call(
            &audio_player(),
            "set_stream",
            &[InferredType::Class("AudioStream".into())],
        )
        .unwrap();
    assert!(
        r.expression.contains("set_stream"),
        "expected 'set_stream' in: {:?}", r.expression
    );
}

// ── AudioStreamPlayer2D mirrors ───────────────────────────────────────────────

#[test]
fn test_audio_player2d_play_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player2d(), "play", &[]).is_some());
}

#[test]
fn test_audio_player2d_is_playing_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player2d(), "is_playing", &[]).is_some());
}

#[test]
fn test_audio_player2d_set_volume_db_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&audio_player2d(), "set_volume_db", &[float_ty()])
            .is_some()
    );
}

// ── AudioStreamPlayer3D mirrors ───────────────────────────────────────────────

#[test]
fn test_audio_player3d_play_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player3d(), "play", &[]).is_some());
}

#[test]
fn test_audio_player3d_stop_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&audio_player3d(), "stop", &[]).is_some());
}

#[test]
fn test_audio_player3d_set_pitch_scale_returns_some() {
    assert!(
        RustGdextApiMap
            .map_method_call(&audio_player3d(), "set_pitch_scale", &[float_ty()])
            .is_some()
    );
}

// ── unknown method returns None ───────────────────────────────────────────────

#[test]
fn test_audio_player_unknown_method_falls_through_to_object_map() {
    // AudioStreamPlayer is a known Node subclass; unknown methods may return None
    // (or Some from map_object_method if it's a generic Object method like has_method)
    // Specifically, a garbage method name must not panic.
    let _result = RustGdextApiMap
        .map_method_call(&audio_player(), "completely_unknown_method_xyz", &[]);
    // Just ensuring no panic; return value is None or a generic object mapping
}
