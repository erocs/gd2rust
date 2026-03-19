use super::*;

#[test]
fn test_match_pattern_wildcard() {
    let p = MatchPattern::Wildcard;
    assert!(matches!(p, MatchPattern::Wildcard));
}

#[test]
fn test_match_pattern_literal_int() {
    let p = MatchPattern::Literal(int_expr(1));
    assert!(matches!(p, MatchPattern::Literal(_)));
}

#[test]
fn test_match_pattern_literal_string() {
    let p = MatchPattern::Literal(Expr {
        span: sp(),
        inferred_type: None,
        kind: ExprKind::StringLit("hello".to_string()),
    });
    assert!(matches!(p, MatchPattern::Literal(_)));
}

#[test]
fn test_match_pattern_literal_bool() {
    let p = MatchPattern::Literal(bool_expr(true));
    assert!(matches!(p, MatchPattern::Literal(_)));
}

#[test]
fn test_match_pattern_binding_inferred_type_none() {
    let p = MatchPattern::Binding { name: spd("x".to_string()), inferred_type: None };
    if let MatchPattern::Binding { name, inferred_type } = &p {
        assert_eq!(name.value, "x");
        assert!(inferred_type.is_none());
    } else {
        panic!("expected Binding");
    }
}

#[test]
fn test_match_pattern_binding_inferred_type_settable() {
    let p = MatchPattern::Binding {
        name: spd("v".to_string()),
        inferred_type: Some(InferredType::Int),
    };
    if let MatchPattern::Binding { inferred_type, .. } = &p {
        assert_eq!(*inferred_type, Some(InferredType::Int));
    }
}

#[test]
fn test_match_pattern_enum_variant() {
    let p = MatchPattern::EnumVariant {
        enum_name: spd("State".to_string()),
        variant: spd("IDLE".to_string()),
    };
    if let MatchPattern::EnumVariant { enum_name, variant } = &p {
        assert_eq!(enum_name.value, "State");
        assert_eq!(variant.value, "IDLE");
    } else {
        panic!("expected EnumVariant");
    }
}

#[test]
fn test_match_pattern_array() {
    let p = MatchPattern::Array(vec![
        MatchPattern::Wildcard,
        MatchPattern::Literal(int_expr(1)),
    ]);
    if let MatchPattern::Array(pats) = &p {
        assert_eq!(pats.len(), 2);
    } else {
        panic!("expected Array");
    }
}

#[test]
fn test_match_pattern_array_empty() {
    let p = MatchPattern::Array(vec![]);
    if let MatchPattern::Array(pats) = &p {
        assert!(pats.is_empty());
    }
}

#[test]
fn test_match_pattern_alternative() {
    let p = MatchPattern::Alternative(vec![
        MatchPattern::Literal(int_expr(1)),
        MatchPattern::Literal(int_expr(2)),
        MatchPattern::Literal(int_expr(3)),
    ]);
    if let MatchPattern::Alternative(pats) = &p {
        assert_eq!(pats.len(), 3);
    } else {
        panic!("expected Alternative");
    }
}

#[test]
fn test_match_arm_no_guard() {
    let arm = MatchArm {
        span: sp(),
        pattern: MatchPattern::Wildcard,
        guard: None,
        body: vec![pass_stmt()],
    };
    assert!(arm.guard.is_none());
}

#[test]
fn test_match_arm_with_guard() {
    let arm = MatchArm {
        span: sp(),
        pattern: MatchPattern::Wildcard,
        guard: Some(bool_expr(true)),
        body: vec![pass_stmt()],
    };
    assert!(arm.guard.is_some());
}

#[test]
fn test_match_stmt_multiple_arms() {
    let stmt = MatchStmt {
        value: name_expr("state"),
        arms: vec![
            MatchArm {
                span: sp(),
                pattern: MatchPattern::Literal(int_expr(0)),
                guard: None,
                body: vec![pass_stmt()],
            },
            MatchArm {
                span: sp(),
                pattern: MatchPattern::Wildcard,
                guard: None,
                body: vec![pass_stmt()],
            },
        ],
    };
    assert_eq!(stmt.arms.len(), 2);
}

#[test]
fn test_match_pattern_debug_clone_eq() {
    let p = MatchPattern::Wildcard;
    let c = p.clone();
    assert_eq!(p, c);
    let _ = format!("{p:?}");
}

#[test]
fn test_match_arm_debug_clone_eq() {
    let arm = MatchArm {
        span: sp(),
        pattern: MatchPattern::Wildcard,
        guard: None,
        body: vec![],
    };
    let c = arm.clone();
    assert_eq!(arm, c);
    let _ = format!("{arm:?}");
}

// TEST-5: empty arms is structurally valid (e.g. after error recovery)
#[test]
fn test_match_stmt_no_arms() {
    let stmt = MatchStmt { value: name_expr("x"), arms: vec![] };
    assert!(stmt.arms.is_empty());
    let _ = stmt.clone();
}

// TEST-4: non-trivial sub-patterns inside Array
#[test]
fn test_match_pattern_array_with_binding_sub_pattern() {
    let p = MatchPattern::Array(vec![
        MatchPattern::Binding { name: spd("head".to_string()), inferred_type: None },
        MatchPattern::Wildcard,
    ]);
    if let MatchPattern::Array(pats) = &p {
        assert_eq!(pats.len(), 2);
        assert!(matches!(pats[0], MatchPattern::Binding { .. }));
    } else {
        panic!("expected Array");
    }
}

#[test]
fn test_match_pattern_array_with_enum_variant_sub_pattern() {
    let p = MatchPattern::Array(vec![
        MatchPattern::EnumVariant {
            enum_name: spd("State".to_string()),
            variant: spd("IDLE".to_string()),
        },
        MatchPattern::Literal(int_expr(0)),
    ]);
    if let MatchPattern::Array(pats) = &p {
        assert_eq!(pats.len(), 2);
        assert!(matches!(pats[0], MatchPattern::EnumVariant { .. }));
    } else {
        panic!("expected Array");
    }
}

#[test]
fn test_match_pattern_nested_array() {
    let inner = MatchPattern::Array(vec![MatchPattern::Wildcard]);
    let outer = MatchPattern::Array(vec![inner, MatchPattern::Literal(int_expr(1))]);
    if let MatchPattern::Array(pats) = &outer {
        assert_eq!(pats.len(), 2);
        assert!(matches!(pats[0], MatchPattern::Array(_)));
    } else {
        panic!("expected Array");
    }
}

// FLAW-4 fix: Rest variant
#[test]
fn test_match_pattern_rest() {
    let p = MatchPattern::Rest;
    assert!(matches!(p, MatchPattern::Rest));
    let c = p.clone();
    assert_eq!(p, c);
    let _ = format!("{p:?}");
}

#[test]
fn test_match_pattern_array_with_rest() {
    // [first, ..] — any array starting with one element
    let p = MatchPattern::Array(vec![
        MatchPattern::Binding { name: spd("first".to_string()), inferred_type: None },
        MatchPattern::Rest,
    ]);
    if let MatchPattern::Array(pats) = &p {
        assert_eq!(pats.len(), 2);
        assert!(matches!(pats[1], MatchPattern::Rest));
    } else {
        panic!("expected Array");
    }
}
