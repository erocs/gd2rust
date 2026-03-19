use super::*;

#[test]
fn test_signal_no_params() {
    let s = Signal { span: sp(), name: spd("health_depleted".to_string()), params: vec![] };
    assert_eq!(s.name.value, "health_depleted");
    assert!(s.params.is_empty());
}

#[test]
fn test_signal_with_params() {
    let p = Param {
        span: sp(),
        name: spd("amount".to_string()),
        type_hint: None,
        default_value: None,
        inferred_type: None,
    };
    let s = Signal { span: sp(), name: spd("damaged".to_string()), params: vec![p] };
    assert_eq!(s.params.len(), 1);
    assert_eq!(s.params[0].name.value, "amount");
}

#[test]
fn test_signal_multiple_params() {
    let make_param = |n: &str| Param {
        span: sp(),
        name: spd(n.to_string()),
        type_hint: None,
        default_value: None,
        inferred_type: None,
    };
    let s = Signal {
        span: sp(),
        name: spd("moved".to_string()),
        params: vec![make_param("old_pos"), make_param("new_pos")],
    };
    assert_eq!(s.params.len(), 2);
}

#[test]
fn test_signal_debug_clone_eq() {
    let s = Signal { span: sp(), name: spd("fired".to_string()), params: vec![] };
    let c = s.clone();
    assert_eq!(s, c);
    let _ = format!("{s:?}");
}
