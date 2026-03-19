use super::*;

#[test]
fn test_static_var_sets_classvar_is_static() {
    // `static var` must set ClassVar.is_static = true.
    // Fails to compile until `pub is_static: bool` is added to `ast::ClassVar`.
    let cv = first_class_var("static var count: int\n");
    assert!(cv.is_static, "expected is_static == true for 'static var'");
}

#[test]
fn test_regular_var_is_not_static() {
    let cv = first_class_var("var x: int\n");
    assert!(!cv.is_static, "expected is_static == false for regular 'var'");
}

#[test]
fn test_static_var_with_initializer() {
    let cv = first_class_var("static var n: int = 5\n");
    assert!(cv.is_static, "expected is_static == true for 'static var' with initializer");
    assert!(cv.default_value.is_some(), "expected default_value to be present");
    assert!(matches!(
        cv.default_value.as_ref().unwrap().kind,
        ExprKind::IntLit(5)
    ));
}
