use super::*;

#[test]
fn test_signal_name() {
    let sig = first_signal("signal health_changed\n");
    assert_eq!(sig.name.value, "health_changed");
}

#[test]
fn test_signal_no_params() {
    let sig = first_signal("signal fired\n");
    assert!(sig.params.is_empty());
}

#[test]
fn test_signal_with_params() {
    let sig = first_signal("signal health_changed(old_val: int, new_val: int)\n");
    assert_eq!(sig.params.len(), 2);
    assert_eq!(sig.params[0].name.value, "old_val");
    assert_eq!(sig.params[1].name.value, "new_val");
}

#[test]
fn test_signal_param_type_hint() {
    let sig = first_signal("signal health_changed(amount: float)\n");
    assert!(matches!(
        sig.params[0].type_hint,
        Some(TypeExpr::Named(ref s)) if s.value == "float"
    ));
}

#[test]
fn test_signal_param_no_type_hint() {
    let sig = first_signal("signal changed(value)\n");
    assert!(sig.params[0].type_hint.is_none());
}
