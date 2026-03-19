use super::*;
use std::path::PathBuf;

#[test]
fn test_named_span_returns_inner_span() {
    let s = Span::new(PathBuf::from("t.gd"), 4, 2, 3);
    let te = TypeExpr::Named(Spanned::new("int".to_string(), s.clone()));
    assert_eq!(te.span(), &s);
}

#[test]
fn test_named_name_returns_str() {
    let te = TypeExpr::Named(spd("Node2D".to_string()));
    assert_eq!(te.name(), "Node2D");
}

#[test]
fn test_parameterized_span_returns_outer_span() {
    let s = Span::new(PathBuf::from("t.gd"), 7, 1, 10);
    let inner = TypeExpr::Named(spd("int".to_string()));
    let te = TypeExpr::Parameterized(Spanned::new("Array".to_string(), s.clone()), vec![inner]);
    assert_eq!(te.span(), &s);
}

#[test]
fn test_parameterized_name_returns_outer_name() {
    let inner = TypeExpr::Named(spd("String".to_string()));
    let te = TypeExpr::Parameterized(spd("Array".to_string()), vec![inner]);
    assert_eq!(te.name(), "Array");
}

#[test]
fn test_parameterized_empty_params() {
    let te = TypeExpr::Parameterized(spd("Dictionary".to_string()), vec![]);
    assert_eq!(te.name(), "Dictionary");
    if let TypeExpr::Parameterized(_, params) = &te {
        assert!(params.is_empty());
    }
}

#[test]
fn test_parameterized_two_type_params() {
    let k = TypeExpr::Named(spd("String".to_string()));
    let v = TypeExpr::Named(spd("int".to_string()));
    let te = TypeExpr::Parameterized(spd("Dictionary".to_string()), vec![k, v]);
    if let TypeExpr::Parameterized(_, params) = &te {
        assert_eq!(params.len(), 2);
        assert_eq!(params[0].name(), "String");
        assert_eq!(params[1].name(), "int");
    } else {
        panic!("expected Parameterized");
    }
}

#[test]
fn test_nested_parameterized() {
    // Array[Array[int]]
    let inner_int = TypeExpr::Named(spd("int".to_string()));
    let inner_array = TypeExpr::Parameterized(spd("Array".to_string()), vec![inner_int]);
    let outer = TypeExpr::Parameterized(spd("Array".to_string()), vec![inner_array]);
    assert_eq!(outer.name(), "Array");
    if let TypeExpr::Parameterized(_, params) = &outer {
        assert_eq!(params[0].name(), "Array");
    }
}

#[test]
fn test_type_expr_debug_clone_eq() {
    let te = TypeExpr::Named(spd("int".to_string()));
    let c = te.clone();
    assert_eq!(te, c);
    let _ = format!("{te:?}");
}

#[test]
fn test_type_expr_named_ne_parameterized() {
    let named = TypeExpr::Named(spd("Array".to_string()));
    let param = TypeExpr::Parameterized(spd("Array".to_string()), vec![]);
    assert_ne!(named, param);
}
