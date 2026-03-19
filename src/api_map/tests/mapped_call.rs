use super::*;

#[test]
fn test_new_sets_expression() {
    let mc = MappedCall::new("x.abs()");
    assert_eq!(mc.expression, "x.abs()");
}

#[test]
fn test_new_has_empty_imports() {
    let mc = MappedCall::new("x.abs()");
    assert!(mc.required_imports.is_empty());
}

#[test]
fn test_with_import_sets_expression() {
    let mc = MappedCall::with_import("rand::random::<i64>()", "use rand;");
    assert_eq!(mc.expression, "rand::random::<i64>()");
}

#[test]
fn test_with_import_sets_single_import() {
    let mc = MappedCall::with_import("rand::random::<i64>()", "use rand;");
    assert_eq!(mc.required_imports.len(), 1);
    assert_eq!(mc.required_imports[0], "use rand;");
}

#[test]
fn test_new_accepts_string_literal() {
    let mc = MappedCall::new("godot_print!()");
    assert_eq!(mc.expression, "godot_print!()");
}

#[test]
fn test_new_accepts_owned_string() {
    let mc = MappedCall::new(String::from("x.len()"));
    assert_eq!(mc.expression, "x.len()");
}

#[test]
fn test_with_import_accepts_owned_strings() {
    let mc = MappedCall::with_import(
        String::from("rand::random::<f64>()"),
        String::from("use rand;"),
    );
    assert_eq!(mc.expression, "rand::random::<f64>()");
    assert!(mc.required_imports.contains(&"use rand;".to_string()));
}

#[test]
fn test_mapped_call_is_clone() {
    let mc = MappedCall::new("x.abs()");
    let cloned = mc.clone();
    assert_eq!(mc, cloned);
}

#[test]
fn test_mapped_call_is_debug() {
    let mc = MappedCall::new("x.abs()");
    let s = format!("{:?}", mc);
    assert!(!s.is_empty());
}

#[test]
fn test_mapped_call_partial_eq_same() {
    let a = MappedCall::new("x.abs()");
    let b = MappedCall::new("x.abs()");
    assert_eq!(a, b);
}

#[test]
fn test_mapped_call_partial_eq_different_expression() {
    let a = MappedCall::new("x.abs()");
    let b = MappedCall::new("x.floor()");
    assert_ne!(a, b);
}

#[test]
fn test_mapped_call_partial_eq_different_imports() {
    let a = MappedCall::with_import("expr", "use rand;");
    let b = MappedCall::with_import("expr", "use rand::Rng;");
    assert_ne!(a, b);
}
