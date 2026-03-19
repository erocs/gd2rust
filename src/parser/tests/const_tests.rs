use super::*;

#[test]
fn test_const_name() {
    let c = first_const("const MAX_HP: int = 100\n");
    assert_eq!(c.name.value, "MAX_HP");
}

#[test]
fn test_const_typed() {
    let c = first_const("const SPEED: float = 200.0\n");
    assert!(matches!(
        c.type_hint,
        Some(TypeExpr::Named(ref s)) if s.value == "float"
    ));
}

#[test]
fn test_const_untyped() {
    let c = first_const("const MAX = 42\n");
    assert!(c.type_hint.is_none());
}

#[test]
fn test_const_int_value() {
    let c = first_const("const MAX_HP = 100\n");
    assert!(matches!(c.value.kind, ExprKind::IntLit(100)));
}

#[test]
fn test_const_string_value() {
    let c = first_const("const LABEL = \"hello\"\n");
    assert!(matches!(c.value.kind, ExprKind::StringLit(ref s) if s == "hello"));
}

#[test]
fn test_const_inferred_type_none_after_parse() {
    let c = first_const("const X: int = 1\n");
    assert!(c.inferred_type.is_none());
}
