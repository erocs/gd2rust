use super::*;

#[test]
fn test_enum_empty_variants() {
    let e = GdEnum { span: sp(), name: spd("State".to_string()), variants: vec![] };
    assert_eq!(e.name.value, "State");
    assert!(e.variants.is_empty());
}

#[test]
fn test_enum_variant_no_explicit_value() {
    let v = EnumVariant { span: sp(), name: spd("IDLE".to_string()), explicit_value: None };
    assert!(v.explicit_value.is_none());
}

#[test]
fn test_enum_variant_with_explicit_value() {
    let v = EnumVariant { span: sp(), name: spd("RUNNING".to_string()), explicit_value: Some(5) };
    assert_eq!(v.explicit_value, Some(5));
}

#[test]
fn test_enum_variant_negative_value() {
    let v = EnumVariant { span: sp(), name: spd("INVALID".to_string()), explicit_value: Some(-1) };
    assert_eq!(v.explicit_value, Some(-1));
}

#[test]
fn test_enum_variant_zero_value() {
    let v = EnumVariant { span: sp(), name: spd("NONE".to_string()), explicit_value: Some(0) };
    assert_eq!(v.explicit_value, Some(0));
}

#[test]
fn test_enum_with_mixed_variants() {
    let e = GdEnum {
        span: sp(),
        name: spd("Direction".to_string()),
        variants: vec![
            EnumVariant { span: sp(), name: spd("NONE".to_string()), explicit_value: Some(0) },
            EnumVariant { span: sp(), name: spd("UP".to_string()), explicit_value: None },
            EnumVariant { span: sp(), name: spd("DOWN".to_string()), explicit_value: None },
            EnumVariant { span: sp(), name: spd("LEFT".to_string()), explicit_value: Some(10) },
        ],
    };
    assert_eq!(e.variants.len(), 4);
    assert_eq!(e.variants[0].explicit_value, Some(0));
    assert!(e.variants[1].explicit_value.is_none());
    assert_eq!(e.variants[3].explicit_value, Some(10));
}

#[test]
fn test_enum_debug_clone_eq() {
    let e = GdEnum {
        span: sp(),
        name: spd("Mode".to_string()),
        variants: vec![
            EnumVariant { span: sp(), name: spd("A".to_string()), explicit_value: None },
        ],
    };
    let c = e.clone();
    assert_eq!(e, c);
    let _ = format!("{e:?}");
}

#[test]
fn test_enum_variant_debug_clone_eq() {
    let v = EnumVariant { span: sp(), name: spd("X".to_string()), explicit_value: Some(42) };
    let c = v.clone();
    assert_eq!(v, c);
    let _ = format!("{v:?}");
}
