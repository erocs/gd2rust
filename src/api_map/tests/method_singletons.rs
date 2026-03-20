use super::*;

fn audio_server() -> InferredType { InferredType::Class("AudioServer".into()) }
fn project_settings() -> InferredType { InferredType::Class("ProjectSettings".into()) }
fn os() -> InferredType { InferredType::Class("OS".into()) }
fn engine() -> InferredType { InferredType::Class("Engine".into()) }
fn time() -> InferredType { InferredType::Class("Time".into()) }

#[test]
fn test_audio_server_unknown_method_returns_some_via_singleton() {
    let r = RustGdextApiMap.map_method_call(&audio_server(), "get_bus_count", &[]);
    assert!(r.is_some(), "AudioServer.get_bus_count should map via singleton");
}

#[test]
fn test_audio_server_singleton_expression_contains_singleton() {
    let r = RustGdextApiMap.map_method_call(&audio_server(), "get_bus_count", &[]).unwrap();
    assert!(
        r.expression.contains("singleton"),
        "expected 'singleton' in: {:?}", r.expression
    );
}

#[test]
fn test_audio_server_singleton_expression_contains_class_name() {
    let r = RustGdextApiMap.map_method_call(&audio_server(), "get_bus_count", &[]).unwrap();
    assert!(
        r.expression.contains("AudioServer"),
        "expected 'AudioServer' in: {:?}", r.expression
    );
}

#[test]
fn test_project_settings_has_setting_returns_some() {
    let r = RustGdextApiMap.map_method_call(
        &project_settings(), "has_setting", &[InferredType::GdString]
    );
    assert!(r.is_some(), "ProjectSettings.has_setting should map via singleton");
}

#[test]
fn test_os_get_name_returns_some() {
    let r = RustGdextApiMap.map_method_call(&os(), "get_name", &[]);
    assert!(r.is_some(), "OS.get_name should map via singleton");
}

#[test]
fn test_engine_is_editor_hint_returns_some() {
    let r = RustGdextApiMap.map_method_call(&engine(), "is_editor_hint", &[]);
    assert!(r.is_some(), "Engine.is_editor_hint should map via singleton");
}

#[test]
fn test_time_get_ticks_msec_returns_some() {
    let r = RustGdextApiMap.map_method_call(&time(), "get_ticks_msec", &[]);
    assert!(r.is_some(), "Time.get_ticks_msec should map via singleton");
}
