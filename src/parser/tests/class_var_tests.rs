use super::*;

#[test]
fn test_class_var_name() {
    let cv = first_class_var("var speed: float\n");
    assert_eq!(cv.name.value, "speed");
}

#[test]
fn test_class_var_typed() {
    let cv = first_class_var("var hp: int\n");
    assert!(matches!(
        cv.type_hint,
        Some(TypeExpr::Named(ref s)) if s.value == "int"
    ));
}

#[test]
fn test_class_var_untyped_no_hint() {
    let cv = first_class_var("var foo\n");
    assert!(cv.type_hint.is_none());
}

#[test]
fn test_class_var_with_default_value() {
    let cv = first_class_var("var speed: float = 200.0\n");
    assert!(cv.default_value.is_some());
    let init = cv.default_value.unwrap();
    assert!(matches!(init.kind, ExprKind::FloatLit(v) if (v - 200.0).abs() < f64::EPSILON));
}

#[test]
fn test_class_var_no_default_value() {
    let cv = first_class_var("var hp: int\n");
    assert!(cv.default_value.is_none());
}

#[test]
fn test_class_var_inferred_type_is_none_after_parse() {
    let cv = first_class_var("var hp: int\n");
    assert!(cv.inferred_type.is_none());
}

#[test]
fn test_class_var_no_annotations_by_default() {
    let cv = first_class_var("var x: int\n");
    assert!(cv.annotations.is_empty());
}

#[test]
fn test_class_var_parameterized_type() {
    let cv = first_class_var("var items: Array[int]\n");
    assert!(matches!(
        cv.type_hint,
        Some(TypeExpr::Parameterized(ref name, ref params))
            if name.value == "Array" && params.len() == 1
    ));
}
