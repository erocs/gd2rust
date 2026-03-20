use super::*;

#[test]
fn test_property_with_getter_parsed() {
    let cv = first_class_var("var hp: int:\n    get:\n        return _hp\n");
    assert!(cv.getter.is_some(), "expected getter to be parsed");
}

#[test]
fn test_property_getter_body_contains_return() {
    let cv = first_class_var("var hp: int:\n    get:\n        return _hp\n");
    let getter = cv.getter.unwrap();
    assert!(!getter.is_empty(), "getter body should not be empty");
    assert!(
        matches!(getter[0].kind, StmtKind::Return(_)),
        "expected return statement in getter"
    );
}

#[test]
fn test_property_with_setter_parsed() {
    let cv = first_class_var("var hp: int:\n    set(val):\n        pass\n");
    assert!(cv.setter.is_some(), "expected setter to be parsed");
}

#[test]
fn test_property_setter_param_name_parsed() {
    let cv = first_class_var("var hp: int:\n    set(val):\n        pass\n");
    let (param, _body) = cv.setter.unwrap();
    assert_eq!(param, "val", "expected setter param name to be 'val'");
}

#[test]
fn test_property_with_getter_and_setter_both_parsed() {
    let cv = first_class_var(
        "var hp: int:\n    get:\n        return _hp\n    set(val):\n        pass\n"
    );
    assert!(cv.getter.is_some(), "expected getter to be parsed");
    assert!(cv.setter.is_some(), "expected setter to be parsed");
}

#[test]
fn test_plain_var_has_no_getter() {
    let cv = first_class_var("var hp: int = 0\n");
    assert!(cv.getter.is_none(), "plain var should have no getter");
}

#[test]
fn test_plain_var_has_no_setter() {
    let cv = first_class_var("var hp: int = 0\n");
    assert!(cv.setter.is_none(), "plain var should have no setter");
}
