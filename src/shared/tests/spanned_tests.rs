use super::*;

#[test]
fn test_spanned_new_stores_value_and_span() {
    let sp = span(4, 2);
    let s = Spanned::new(42u32, sp.clone());
    assert_eq!(s.value, 42u32);
    assert_eq!(s.span, sp);
}

#[test]
fn test_spanned_dummy_stores_value() {
    let s = Spanned::dummy("hello");
    assert_eq!(s.value, "hello");
}

#[test]
fn test_spanned_dummy_debuggable() {
    let s = Spanned::dummy(99i32);
    let _ = format!("{s:?}");
}

#[test]
fn test_spanned_map_transforms_value() {
    let sp = span(1, 1);
    let s = Spanned::new(10i32, sp.clone());
    let mapped = s.map(|v| v * 3);
    assert_eq!(mapped.value, 30i32);
}

#[test]
fn test_spanned_map_preserves_span() {
    let sp = span(7, 4);
    let s = Spanned::new(10i32, sp.clone());
    let mapped = s.map(|v| v.to_string());
    assert_eq!(mapped.span, sp);
}

#[test]
fn test_spanned_map_can_change_type() {
    let s = Spanned::dummy(42u32);
    let mapped: Spanned<String> = s.map(|v| format!("val={v}"));
    assert_eq!(mapped.value, "val=42");
}

#[test]
fn test_spanned_eq_same_value_and_span() {
    let sp = span(1, 1);
    let a = Spanned::new(99u8, sp.clone());
    let b = Spanned::new(99u8, sp.clone());
    assert_eq!(a, b);
}

#[test]
fn test_spanned_neq_different_value() {
    let sp = span(1, 1);
    let a = Spanned::new(1u8, sp.clone());
    let b = Spanned::new(2u8, sp.clone());
    assert_ne!(a, b);
}

#[test]
fn test_spanned_neq_different_span() {
    let a = Spanned::new(5u8, span(1, 1));
    let b = Spanned::new(5u8, span(1, 2));
    assert_ne!(a, b);
}

#[test]
fn test_spanned_clone_is_equal() {
    let s = Spanned::new(vec![1u8, 2, 3], span(3, 3));
    assert_eq!(s.clone(), s);
}

#[test]
fn test_spanned_with_bool_value() {
    let s = Spanned::new(true, span(2, 5));
    assert!(s.value);
    let mapped = s.map(|b| !b);
    assert!(!mapped.value);
}

#[test]
fn test_spanned_with_string_value() {
    let s = Spanned::new(String::from("func"), span(1, 1));
    assert_eq!(s.value, "func");
}
