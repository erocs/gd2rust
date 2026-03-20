use super::*;
use std::path::PathBuf;

fn make_func() -> Func {
    Func {
        span: sp(),
        name: spd("my_func".to_string()),
        params: vec![],
        return_type: None,
        body: vec![],
        is_static: false,
        is_coroutine: false,
        is_virtual: false,
        virtual_trait: None,
        inferred_return_type: None,
    }
}

fn make_class_var() -> ClassVar {
    ClassVar {
        span: sp(),
        name: spd("x".to_string()),
        type_hint: None,
        default_value: None,
        annotations: vec![],
        inferred_type: None,
        is_static: false,
        getter: None,
        setter: None,
    }
}

fn make_signal() -> Signal {
    Signal { span: sp(), name: spd("fired".to_string()), params: vec![] }
}

fn make_enum() -> GdEnum {
    GdEnum { span: sp(), name: spd("State".to_string()), variants: vec![] }
}

fn make_const() -> Const {
    Const {
        span: sp(),
        name: spd("MAX_SPEED".to_string()),
        type_hint: None,
        value: int_expr(100),
        inferred_type: None,
    }
}

fn make_inner_class() -> InnerClass {
    InnerClass { span: sp(), name: spd("Inner".to_string()), extends: None, items: vec![] }
}

// as_func
#[test]
fn test_item_func_as_func_returns_some() {
    let item = Item::Func(make_func());
    assert!(item.as_func().is_some());
}

#[test]
fn test_item_func_as_func_name_correct() {
    let item = Item::Func(make_func());
    assert_eq!(item.as_func().unwrap().name.value, "my_func");
}

#[test]
fn test_item_non_func_as_func_returns_none() {
    assert!(Item::ClassVar(make_class_var()).as_func().is_none());
    assert!(Item::Signal(make_signal()).as_func().is_none());
    assert!(Item::Enum(make_enum()).as_func().is_none());
    assert!(Item::Const(make_const()).as_func().is_none());
    assert!(Item::InnerClass(make_inner_class()).as_func().is_none());
}

// as_class_var
#[test]
fn test_item_class_var_as_class_var_returns_some() {
    assert!(Item::ClassVar(make_class_var()).as_class_var().is_some());
}

#[test]
fn test_item_non_class_var_as_class_var_returns_none() {
    assert!(Item::Func(make_func()).as_class_var().is_none());
    assert!(Item::Signal(make_signal()).as_class_var().is_none());
    assert!(Item::Enum(make_enum()).as_class_var().is_none());
    assert!(Item::Const(make_const()).as_class_var().is_none());
    assert!(Item::InnerClass(make_inner_class()).as_class_var().is_none());
}

// as_signal
#[test]
fn test_item_signal_as_signal_returns_some() {
    assert!(Item::Signal(make_signal()).as_signal().is_some());
}

#[test]
fn test_item_non_signal_as_signal_returns_none() {
    assert!(Item::Func(make_func()).as_signal().is_none());
    assert!(Item::ClassVar(make_class_var()).as_signal().is_none());
    assert!(Item::Enum(make_enum()).as_signal().is_none());
    assert!(Item::Const(make_const()).as_signal().is_none());
    assert!(Item::InnerClass(make_inner_class()).as_signal().is_none());
}

// as_enum
#[test]
fn test_item_enum_as_enum_returns_some() {
    assert!(Item::Enum(make_enum()).as_enum().is_some());
}

#[test]
fn test_item_non_enum_as_enum_returns_none() {
    assert!(Item::Func(make_func()).as_enum().is_none());
    assert!(Item::ClassVar(make_class_var()).as_enum().is_none());
    assert!(Item::Const(make_const()).as_enum().is_none());
    assert!(Item::Signal(make_signal()).as_enum().is_none());
    assert!(Item::InnerClass(make_inner_class()).as_enum().is_none());
}

// as_const
#[test]
fn test_item_const_as_const_returns_some() {
    assert!(Item::Const(make_const()).as_const().is_some());
}

#[test]
fn test_item_non_const_as_const_returns_none() {
    assert!(Item::Func(make_func()).as_const().is_none());
    assert!(Item::Signal(make_signal()).as_const().is_none());
    assert!(Item::InnerClass(make_inner_class()).as_const().is_none());
    assert!(Item::ClassVar(make_class_var()).as_const().is_none());
    assert!(Item::Enum(make_enum()).as_const().is_none());
}

// as_inner_class
#[test]
fn test_item_inner_class_as_inner_class_returns_some() {
    assert!(Item::InnerClass(make_inner_class()).as_inner_class().is_some());
}

#[test]
fn test_item_non_inner_class_as_inner_class_returns_none() {
    assert!(Item::Func(make_func()).as_inner_class().is_none());
    assert!(Item::ClassVar(make_class_var()).as_inner_class().is_none());
    assert!(Item::Enum(make_enum()).as_inner_class().is_none());
    assert!(Item::Signal(make_signal()).as_inner_class().is_none());
    assert!(Item::Const(make_const()).as_inner_class().is_none());
}

// span()
#[test]
fn test_item_func_span_delegates_to_inner() {
    let mut f = make_func();
    f.span = Span::new(PathBuf::from("t.gd"), 5, 1, 4);
    assert_eq!(Item::Func(f).span().line, 5);
}

#[test]
fn test_item_class_var_span_delegates_to_inner() {
    let mut cv = make_class_var();
    cv.span = Span::new(PathBuf::from("t.gd"), 10, 3, 6);
    assert_eq!(Item::ClassVar(cv).span().line, 10);
}

#[test]
fn test_item_signal_span_delegates_to_inner() {
    let mut s = make_signal();
    s.span = Span::new(PathBuf::from("t.gd"), 2, 1, 6);
    assert_eq!(Item::Signal(s).span().line, 2);
}

#[test]
fn test_item_enum_span_delegates_to_inner() {
    let mut e = make_enum();
    e.span = Span::new(PathBuf::from("t.gd"), 7, 1, 4);
    assert_eq!(Item::Enum(e).span().line, 7);
}

#[test]
fn test_item_const_span_delegates_to_inner() {
    let mut c = make_const();
    c.span = Span::new(PathBuf::from("t.gd"), 3, 1, 5);
    assert_eq!(Item::Const(c).span().line, 3);
}

#[test]
fn test_item_inner_class_span_delegates_to_inner() {
    let mut ic = make_inner_class();
    ic.span = Span::new(PathBuf::from("t.gd"), 15, 1, 5);
    assert_eq!(Item::InnerClass(ic).span().line, 15);
}

// derive traits
#[test]
fn test_item_debug_clone_eq() {
    let item = Item::Func(make_func());
    let c = item.clone();
    assert_eq!(item, c);
    let _ = format!("{item:?}");
}
