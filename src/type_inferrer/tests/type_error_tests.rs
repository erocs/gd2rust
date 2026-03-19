use super::*;

#[test]
fn test_unknown_name_debug() {
    let e = TypeError::UnknownName { name: "foo".to_string(), span: Span::dummy() };
    let s = format!("{e:?}");
    assert!(s.contains("UnknownName"), "expected \"UnknownName\" in debug output, got: {s}");
}

#[test]
fn test_unknown_name_clone() {
    let e = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
    assert_eq!(e.clone(), e);
}

#[test]
fn test_unknown_name_partial_eq_same() {
    let e1 = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
    let e2 = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
    assert_eq!(e1, e2);
}

#[test]
fn test_unknown_name_partial_eq_different() {
    let e1 = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
    let e2 = TypeError::UnknownName { name: "y".to_string(), span: Span::dummy() };
    assert_ne!(e1, e2);
}

#[test]
fn test_unknown_member_debug() {
    let e = TypeError::UnknownMember {
        ty: InferredType::Int,
        member: "foo".to_string(),
        span: Span::dummy(),
    };
    let s = format!("{e:?}");
    assert!(s.contains("UnknownMember"), "expected \"UnknownMember\" in debug output, got: {s}");
}

#[test]
fn test_unknown_member_clone() {
    let e = TypeError::UnknownMember {
        ty: InferredType::Float,
        member: "bar".to_string(),
        span: Span::dummy(),
    };
    assert_eq!(e.clone(), e);
}

#[test]
fn test_arity_mismatch_debug() {
    let e = TypeError::ArityMismatch {
        func_name: "add".to_string(),
        expected: 2,
        found: 1,
        span: Span::dummy(),
    };
    let s = format!("{e:?}");
    assert!(s.contains("ArityMismatch"), "expected \"ArityMismatch\" in debug output, got: {s}");
}

#[test]
fn test_arity_mismatch_clone_eq() {
    let e = TypeError::ArityMismatch {
        func_name: "add".to_string(),
        expected: 2,
        found: 1,
        span: Span::dummy(),
    };
    assert_eq!(e.clone(), e);
}

#[test]
fn test_arity_mismatch_different_counts_not_equal() {
    let e1 = TypeError::ArityMismatch {
        func_name: "f".to_string(),
        expected: 1,
        found: 2,
        span: Span::dummy(),
    };
    let e2 = TypeError::ArityMismatch {
        func_name: "f".to_string(),
        expected: 1,
        found: 3,
        span: Span::dummy(),
    };
    assert_ne!(e1, e2);
}

#[test]
fn test_unknown_type_debug() {
    let e = TypeError::UnknownType { name: "MyClass".to_string(), span: Span::dummy() };
    let s = format!("{e:?}");
    assert!(s.contains("UnknownType"), "expected \"UnknownType\" in debug output, got: {s}");
}

#[test]
fn test_unknown_type_clone_eq() {
    let e = TypeError::UnknownType { name: "Foo".to_string(), span: Span::dummy() };
    assert_eq!(e.clone(), e);
}

#[test]
fn test_inference_cycle_debug() {
    let e = TypeError::InferenceCycle {
        names: vec!["a".to_string(), "b".to_string()],
        span: Span::dummy(),
    };
    let s = format!("{e:?}");
    assert!(s.contains("InferenceCycle"), "expected \"InferenceCycle\" in debug output, got: {s}");
}

#[test]
fn test_inference_cycle_clone_eq() {
    let e = TypeError::InferenceCycle {
        names: vec!["a".to_string()],
        span: Span::dummy(),
    };
    assert_eq!(e.clone(), e);
}

#[test]
fn test_inference_cycle_different_names_not_equal() {
    let e1 = TypeError::InferenceCycle {
        names: vec!["a".to_string()],
        span: Span::dummy(),
    };
    let e2 = TypeError::InferenceCycle {
        names: vec!["b".to_string()],
        span: Span::dummy(),
    };
    assert_ne!(e1, e2);
}

#[test]
fn test_into_diagnostic_unknown_name_is_error() {
    let e = TypeError::UnknownName { name: "x".to_string(), span: Span::dummy() };
    assert!(e.into_diagnostic().is_error());
}

#[test]
fn test_into_diagnostic_unknown_member_is_error() {
    let e = TypeError::UnknownMember {
        ty: InferredType::Bool,
        member: "size".to_string(),
        span: Span::dummy(),
    };
    assert!(e.into_diagnostic().is_error());
}

#[test]
fn test_into_diagnostic_arity_mismatch_is_error() {
    let e = TypeError::ArityMismatch {
        func_name: "foo".to_string(),
        expected: 3,
        found: 0,
        span: Span::dummy(),
    };
    assert!(e.into_diagnostic().is_error());
}

#[test]
fn test_into_diagnostic_unknown_type_is_warning() {
    // Contract: unresolvable type annotation → Variant + Warning (not error)
    let e = TypeError::UnknownType { name: "Missing".to_string(), span: Span::dummy() };
    assert!(e.into_diagnostic().is_warning());
}

#[test]
fn test_into_diagnostic_inference_cycle_is_error() {
    let e = TypeError::InferenceCycle {
        names: vec!["x".to_string()],
        span: Span::dummy(),
    };
    assert!(e.into_diagnostic().is_error());
}

#[test]
fn test_into_diagnostic_inference_cycle_message_contains_names() {
    let e = TypeError::InferenceCycle {
        names: vec!["foo".to_string(), "bar".to_string()],
        span: Span::dummy(),
    };
    let d = e.into_diagnostic();
    assert!(
        d.message.contains("foo") || d.message.contains("bar"),
        "expected message to contain \"foo\" or \"bar\", got: {}",
        d.message
    );
}

#[test]
fn test_span_unknown_name() {
    let span = Span::new(PathBuf::from("a.gd"), 3, 5, 4);
    let e = TypeError::UnknownName { name: "x".to_string(), span: span.clone() };
    assert_eq!(e.span(), &span);
}

#[test]
fn test_span_unknown_member() {
    let span = Span::new(PathBuf::from("b.gd"), 1, 1, 2);
    let e = TypeError::UnknownMember {
        ty: InferredType::Int,
        member: "x".to_string(),
        span: span.clone(),
    };
    assert_eq!(e.span(), &span);
}

#[test]
fn test_span_arity_mismatch() {
    let span = Span::new(PathBuf::from("c.gd"), 7, 3, 5);
    let e = TypeError::ArityMismatch {
        func_name: "f".to_string(),
        expected: 1,
        found: 2,
        span: span.clone(),
    };
    assert_eq!(e.span(), &span);
}

#[test]
fn test_span_unknown_type() {
    let span = Span::new(PathBuf::from("d.gd"), 2, 8, 6);
    let e = TypeError::UnknownType { name: "X".to_string(), span: span.clone() };
    assert_eq!(e.span(), &span);
}

#[test]
fn test_span_inference_cycle() {
    let span = Span::new(PathBuf::from("e.gd"), 10, 1, 1);
    let e = TypeError::InferenceCycle { names: vec![], span: span.clone() };
    assert_eq!(e.span(), &span);
}
