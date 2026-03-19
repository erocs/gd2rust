use super::*;

#[test]
fn test_func_with_await_is_coroutine() {
    let result = infer_str("func load_data():\n    await signal_done\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_coroutine);
}

#[test]
fn test_func_without_await_not_coroutine() {
    let result = infer_str("func update(delta: float):\n    pass\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(!f.is_coroutine);
}

#[test]
fn test_coroutine_flag_preserved_after_infer() {
    // Parser sets is_coroutine; inferrer must not clear it
    let result = infer_str("func do_async():\n    await signal_done\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(f.is_coroutine);
}

#[test]
fn test_non_coroutine_flag_preserved_after_infer() {
    let result = infer_str("func sync_work():\n    var x = 1\n");
    let f = result.file.items[0].as_func().unwrap();
    assert!(!f.is_coroutine);
}
