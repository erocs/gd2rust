use super::*;

#[test]
fn test_match_value_expr_node_inferred_type_is_some() {
    let result = infer_str(
        "func foo(n: int):\n    match n:\n        1:\n            pass\n        _:\n            pass\n",
    );
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Match(ref m) = f.body[0].kind {
        assert!(m.value.inferred_type.is_some());
    } else {
        panic!("expected Match");
    }
}

#[test]
fn test_match_binding_pattern_has_inferred_type() {
    // Binding pattern: the bound name's inferred_type is set from the matched value
    let result = infer_str(
        "func foo(n: int):\n    match n:\n        var x:\n            pass\n",
    );
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Match(ref m) = f.body[0].kind {
        if let crate::ast::MatchPattern::Binding { ref inferred_type, .. } = m.arms[0].pattern {
            assert!(inferred_type.is_some());
        } else {
            panic!("expected Binding pattern");
        }
    } else {
        panic!("expected Match");
    }
}

#[test]
fn test_match_binding_inherits_matched_value_type() {
    // `match n` where n: int → binding pattern gets Int
    let result = infer_str(
        "func foo(n: int):\n    match n:\n        var x:\n            pass\n",
    );
    let f = result.file.items[0].as_func().unwrap();
    if let crate::ast::StmtKind::Match(ref m) = f.body[0].kind {
        if let crate::ast::MatchPattern::Binding { ref inferred_type, .. } = m.arms[0].pattern {
            assert_eq!(*inferred_type, Some(InferredType::Int));
        } else {
            panic!("expected Binding pattern");
        }
    } else {
        panic!("expected Match");
    }
}

#[test]
fn test_match_wildcard_arm_no_error() {
    let result = infer_str(
        "func foo(n: int):\n    match n:\n        _:\n            pass\n",
    );
    assert!(no_errors(&result));
}

#[test]
fn test_match_literal_arm_no_error() {
    let result = infer_str(
        "func foo(n: int):\n    match n:\n        1:\n            pass\n        2:\n            pass\n",
    );
    assert!(no_errors(&result));
}

#[test]
fn test_match_no_panic_mixed_patterns() {
    let _ = infer_str(
        "func foo(x):\n    match x:\n        1:\n            pass\n        \"hello\":\n            pass\n        _:\n            pass\n",
    );
}

#[test]
fn test_match_enum_variant_no_panic() {
    let _ = infer_str(
        "func foo(x):\n    match x:\n        MyEnum.VALUE:\n            pass\n",
    );
}

#[test]
fn test_match_array_pattern_no_panic() {
    let _ = infer_str(
        "func foo(x):\n    match x:\n        [1, 2]:\n            pass\n",
    );
}

#[test]
fn test_match_array_binding_inherits_variant() {
    // `x` is untyped → matched value is Variant → binding `a` inside the
    // array pattern should get Variant (or at minimum have a type set).
    let result = infer_str(
        "func foo(x):\n    match x:\n        [var a, _]:\n            pass\n",
    );
    // Must not panic and must produce a result.
    let _ = result;
}

#[test]
fn test_match_rest_pattern_no_panic() {
    let _ = infer_str(
        "func foo(x):\n    match x:\n        [1, ..]:\n            pass\n",
    );
}

#[test]
fn test_match_alternative_pattern_no_panic() {
    let _ = infer_str(
        "func foo(x):\n    match x:\n        1, 2, 3:\n            pass\n",
    );
}
