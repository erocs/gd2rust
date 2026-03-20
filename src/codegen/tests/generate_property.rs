use super::*;

#[test]
fn test_property_with_getter_emits_get_method() {
    // A var with a getter block should generate a get_<name> method
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    get:\n        return 100\n"
    );
    assert!(
        src.source.contains("get_hp") || src.source.contains("fn get_hp"),
        "expected 'get_hp' in source:\n{}", src.source
    );
}

#[test]
fn test_property_with_setter_emits_set_method() {
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    set(val):\n        pass\n"
    );
    assert!(
        src.source.contains("set_hp") || src.source.contains("fn set_hp"),
        "expected 'set_hp' in source:\n{}", src.source
    );
}

#[test]
fn test_property_getter_has_func_attribute() {
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    get:\n        return 100\n"
    );
    assert!(
        src.source.contains("#[func]"),
        "expected '#[func]' attribute on property getter in source:\n{}", src.source
    );
}

#[test]
fn test_property_setter_has_func_attribute() {
    let src = full_pipeline(
        "extends Node\nvar hp: int:\n    set(val):\n        pass\n"
    );
    assert!(
        src.source.contains("#[func]"),
        "expected '#[func]' attribute on property setter in source:\n{}", src.source
    );
}
