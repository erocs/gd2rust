use super::*;

#[test]
fn test_as_func_returns_some_for_func() {
    let file = parse_str("func f():\n    pass\n");
    assert!(file.items[0].as_func().is_some());
}

#[test]
fn test_as_func_returns_none_for_var() {
    let file = parse_str("var x: int\n");
    assert!(file.items[0].as_func().is_none());
}

#[test]
fn test_as_class_var_returns_some_for_var() {
    let file = parse_str("var x: int\n");
    assert!(file.items[0].as_class_var().is_some());
}

#[test]
fn test_as_class_var_returns_none_for_func() {
    let file = parse_str("func f():\n    pass\n");
    assert!(file.items[0].as_class_var().is_none());
}

#[test]
fn test_as_signal_returns_some_for_signal() {
    let file = parse_str("signal fired\n");
    assert!(file.items[0].as_signal().is_some());
}

#[test]
fn test_as_signal_returns_none_for_func() {
    let file = parse_str("func f():\n    pass\n");
    assert!(file.items[0].as_signal().is_none());
}

#[test]
fn test_as_enum_returns_some_for_enum() {
    let file = parse_str("enum State { A, B }\n");
    assert!(file.items[0].as_enum().is_some());
}

#[test]
fn test_as_enum_returns_none_for_var() {
    let file = parse_str("var x: int\n");
    assert!(file.items[0].as_enum().is_none());
}

#[test]
fn test_as_const_returns_some_for_const() {
    let file = parse_str("const X = 1\n");
    assert!(file.items[0].as_const().is_some());
}

#[test]
fn test_as_const_returns_none_for_var() {
    let file = parse_str("var x: int\n");
    assert!(file.items[0].as_const().is_none());
}

#[test]
fn test_as_inner_class_returns_some_for_inner_class() {
    let file = parse_str("class Bullet:\n    pass\n");
    assert!(file.items[0].as_inner_class().is_some());
}

#[test]
fn test_as_inner_class_returns_none_for_func() {
    let file = parse_str("func f():\n    pass\n");
    assert!(file.items[0].as_inner_class().is_none());
}
