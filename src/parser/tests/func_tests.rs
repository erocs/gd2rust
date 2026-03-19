use super::*;

#[test]
fn test_func_name() {
    let f = first_func("func take_damage():\n    pass\n");
    assert_eq!(f.name.value, "take_damage");
}

#[test]
fn test_func_no_params() {
    let f = first_func("func ready():\n    pass\n");
    assert!(f.params.is_empty());
}

#[test]
fn test_func_one_typed_param() {
    let f = first_func("func take_damage(amount: int):\n    pass\n");
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.params[0].name.value, "amount");
    assert!(matches!(
        f.params[0].type_hint,
        Some(TypeExpr::Named(ref s)) if s.value == "int"
    ));
}

#[test]
fn test_func_multiple_typed_params() {
    let f = first_func("func lerp(a: float, b: float, t: float):\n    pass\n");
    assert_eq!(f.params.len(), 3);
}

#[test]
fn test_func_untyped_param() {
    let f = first_func("func process(delta):\n    pass\n");
    assert_eq!(f.params.len(), 1);
    assert!(f.params[0].type_hint.is_none());
}

#[test]
fn test_func_param_with_default() {
    let f = first_func("func greet(msg: String = \"hello\"):\n    pass\n");
    assert!(f.params[0].default_value.is_some());
}

#[test]
fn test_func_param_typed_default_int() {
    // func f(x: int = 5) — typed parameter with default int literal
    let f = first_func("func f(x: int = 5):\n    pass\n");
    let default_val = f.params[0].default_value.as_ref().expect("default_value should be Some");
    assert!(matches!(default_val.kind, ExprKind::IntLit(5)));
}

#[test]
fn test_func_param_inferred_default_string() {
    // func f(y := "hello") — walrus-style inferred parameter with default
    let f = first_func("func f(y := \"hello\"):\n    pass\n");
    let default_val = f.params[0].default_value.as_ref().expect("default_value should be Some");
    assert!(matches!(default_val.kind, ExprKind::StringLit(ref s) if s == "hello"));
}

#[test]
fn test_func_mixed_typed_and_inferred_defaults() {
    // func f(x: int = 5, y := "hello") — both forms in one signature
    let f = first_func("func f(x: int = 5, y := \"hello\"):\n    pass\n");
    assert_eq!(f.params.len(), 2);
    assert!(f.params[0].default_value.is_some(), "x should have a default");
    assert!(f.params[1].default_value.is_some(), "y should have a default");
}

#[test]
fn test_func_return_type_void() {
    let f = first_func("func reset() -> void:\n    pass\n");
    assert!(matches!(
        f.return_type,
        Some(TypeExpr::Named(ref s)) if s.value == "void"
    ));
}

#[test]
fn test_func_return_type_named() {
    let f = first_func("func get_hp() -> int:\n    return 100\n");
    assert!(matches!(
        f.return_type,
        Some(TypeExpr::Named(ref s)) if s.value == "int"
    ));
}

#[test]
fn test_func_no_return_type() {
    let f = first_func("func process(delta):\n    pass\n");
    assert!(f.return_type.is_none());
}

#[test]
fn test_func_is_static_false_by_default() {
    let f = first_func("func foo():\n    pass\n");
    assert!(!f.is_static);
}

#[test]
fn test_func_is_static_true() {
    let f = first_func("static func create() -> Node:\n    pass\n");
    assert!(f.is_static);
}

#[test]
fn test_func_is_coroutine_false_without_await() {
    let f = first_func("func foo():\n    pass\n");
    assert!(!f.is_coroutine);
}

#[test]
fn test_func_is_coroutine_false_when_await_only_in_nested_lambda() {
    // await inside a nested lambda must NOT set is_coroutine on the outer func.
    // Each Func node tracks only awaits in its own body.
    let f = first_func(
        "func outer():\n    var fn := func():\n        await some_signal\n    fn.call()\n",
    );
    assert!(
        !f.is_coroutine,
        "outer func should NOT be marked coroutine — await belongs to the nested lambda",
    );
}

#[test]
fn test_func_is_coroutine_true_with_await_direct() {
    let f = first_func("func fetch():\n    await some_signal\n");
    assert!(f.is_coroutine);
}

#[test]
fn test_func_is_coroutine_true_with_await_in_if() {
    let f = first_func(
        "func foo(cond: bool):\n    if cond:\n        await some_signal\n",
    );
    assert!(f.is_coroutine);
}

#[test]
fn test_func_is_coroutine_true_with_await_in_while() {
    let f = first_func(
        "func loop():\n    while true:\n        await get_tree().process_frame\n",
    );
    assert!(f.is_coroutine);
}

#[test]
fn test_func_is_coroutine_true_with_await_in_for() {
    let f = first_func(
        "func load_all(items: Array):\n    for item in items:\n        await item.load()\n",
    );
    assert!(f.is_coroutine);
}

#[test]
fn test_func_is_virtual_false_after_parse() {
    let f = first_func("func _ready():\n    pass\n");
    assert!(!f.is_virtual);
}

#[test]
fn test_func_virtual_trait_none_after_parse() {
    let f = first_func("func _ready():\n    pass\n");
    assert!(f.virtual_trait.is_none());
}

#[test]
fn test_func_inferred_return_type_none_after_parse() {
    let f = first_func("func foo() -> int:\n    return 1\n");
    assert!(f.inferred_return_type.is_none());
}

#[test]
fn test_func_param_inferred_type_none_after_parse() {
    let f = first_func("func foo(x: int):\n    pass\n");
    assert!(f.params[0].inferred_type.is_none());
}

#[test]
fn test_func_body_pass() {
    let f = first_func("func foo():\n    pass\n");
    assert_eq!(f.body.len(), 1);
    assert!(matches!(f.body[0].kind, StmtKind::Pass));
}

#[test]
fn test_func_signature() {
    let f = first_func("func take_damage(amount: int) -> void:\n    pass\n");
    assert_eq!(f.name.value, "take_damage");
    assert_eq!(f.params.len(), 1);
    assert_eq!(f.params[0].name.value, "amount");
}
