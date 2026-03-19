use super::*;

#[test]
fn test_emit_signal_no_args() {
    // `emit_signal("died")` with no data args must emit the correct gdext call
    // with an empty slice `&[]`.
    let src = full_pipeline(
        "extends Node\nsignal died\nfunc die() -> void:\n    emit_signal(\"died\")\n"
    );
    assert!(
        src.source.contains("emit_signal") || src.source.contains("died"),
        "expected emit_signal output in source:\n{}", src.source
    );
    assert!(
        src.source.contains("&[]"),
        "expected '&[]' empty args slice for no-arg emit_signal:\n{}", src.source
    );
}

#[test]
fn test_emit_signal_single_arg_wrapped() {
    // `emit_signal("hp_changed", amount)` must wrap the data arg in `.to_variant()`.
    let src = full_pipeline(
        "extends Node\nsignal hp_changed(new_hp: int)\nfunc take_damage(amount: int) -> void:\n    emit_signal(\"hp_changed\", amount)\n"
    );
    assert!(
        src.source.contains("to_variant()"),
        "expected '.to_variant()' wrapping on signal data arg:\n{}", src.source
    );
}

#[test]
fn test_emit_signal_multiple_args_all_wrapped() {
    // Every data arg beyond the signal name must be wrapped in `.to_variant()`.
    let src = full_pipeline(
        "extends Node\nsignal stats_changed(hp: int, mp: int)\nfunc update(h: int, m: int) -> void:\n    emit_signal(\"stats_changed\", h, m)\n"
    );
    // Both h and m must be wrapped.
    let variant_count = src.source.matches("to_variant()").count();
    assert!(
        variant_count >= 2,
        "expected at least 2 '.to_variant()' calls for 2 data args; found {variant_count}:\n{}", src.source
    );
}

#[test]
fn test_connect_call_emitted() {
    // `connect("signal_name", callable)` must be mapped to a gdext call.
    // After Phase 3, connect must not fall through to verbatim.
    let src = full_pipeline(
        "extends Node\nsignal died\nfunc setup() -> void:\n    connect(\"died\", some_callable)\n"
    );
    // After implementation: self.base_mut().connect(...) or similar.
    assert!(
        src.source.contains("base_mut().connect(") || src.source.contains("base().connect("),
        "expected connect to be routed through self.base_mut() or self.base():\n{}", src.source
    );
}

#[test]
fn test_disconnect_call_emitted() {
    // `disconnect("signal_name", callable)` must be mapped to a gdext call.
    let src = full_pipeline(
        "extends Node\nsignal died\nfunc teardown() -> void:\n    disconnect(\"died\", some_callable)\n"
    );
    assert!(
        src.source.contains("base_mut().disconnect(") || src.source.contains("base().disconnect("),
        "expected disconnect to be routed through self.base_mut() or self.base():\n{}", src.source
    );
}
