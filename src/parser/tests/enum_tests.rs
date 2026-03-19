use super::*;

#[test]
fn test_enum_name() {
    let e = first_enum("enum State { IDLE, RUN, JUMP }\n");
    assert_eq!(e.name.value, "State");
}

#[test]
fn test_enum_variant_count() {
    let e = first_enum("enum State { IDLE, RUN, JUMP }\n");
    assert_eq!(e.variants.len(), 3);
}

#[test]
fn test_enum_variant_names() {
    let e = first_enum("enum Color { RED, GREEN, BLUE }\n");
    assert_eq!(e.variants[0].name.value, "RED");
    assert_eq!(e.variants[1].name.value, "GREEN");
    assert_eq!(e.variants[2].name.value, "BLUE");
}

#[test]
fn test_enum_variant_auto_value_is_none() {
    let e = first_enum("enum State { IDLE, RUN }\n");
    assert!(e.variants[0].explicit_value.is_none());
    assert!(e.variants[1].explicit_value.is_none());
}

#[test]
fn test_enum_variant_explicit_value() {
    let e = first_enum("enum Code { OK = 0, FAIL = 1 }\n");
    assert_eq!(e.variants[0].explicit_value, Some(0));
    assert_eq!(e.variants[1].explicit_value, Some(1));
}

#[test]
fn test_enum_variant_mixed_explicit_auto() {
    let e = first_enum("enum Flags { A = 1, B, C = 4 }\n");
    assert_eq!(e.variants[0].explicit_value, Some(1));
    assert!(e.variants[1].explicit_value.is_none());
    assert_eq!(e.variants[2].explicit_value, Some(4));
}

#[test]
fn test_enum_single_variant() {
    let e = first_enum("enum Singleton { ONLY }\n");
    assert_eq!(e.variants.len(), 1);
}
