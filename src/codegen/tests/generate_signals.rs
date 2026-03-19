use super::*;

#[test]
fn test_signal_declaration_has_signal_attribute() {
    let src = full_pipeline(
        "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
    );
    assert!(
        src.source.contains("#[signal]"),
        "expected '#[signal]' in source:\n{}", src.source
    );
}

#[test]
fn test_signal_name_present_in_output() {
    let src = full_pipeline(
        "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
    );
    assert!(
        src.source.contains("health_changed"),
        "expected 'health_changed' in source:\n{}", src.source
    );
}

#[test]
fn test_signal_params_typed() {
    let src = full_pipeline(
        "extends Node\nsignal health_changed(old_val: int, new_val: int)\n"
    );
    assert!(
        src.source.contains("old_val: i64"),
        "expected 'old_val: i64' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("new_val: i64"),
        "expected 'new_val: i64' in source:\n{}", src.source
    );
}

#[test]
fn test_signal_no_params_emitted() {
    let src = full_pipeline("extends Node\nsignal died()\n");
    assert!(
        src.source.contains("died"),
        "expected 'died' in source:\n{}", src.source
    );
}
