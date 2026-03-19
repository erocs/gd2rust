use super::*;

#[test]
fn test_mock_returns_some_for_free_call() {
    let am = MockApiMap::always_some("foo()");
    let result = am.map_free_call("anything", &[]);
    assert!(result.is_some());
    assert_eq!(result.unwrap().expression, "foo()");
}

#[test]
fn test_mock_returns_none_for_free_call() {
    let am = MockApiMap::always_none();
    assert!(am.map_free_call("anything", &[]).is_none());
}

#[test]
fn test_mock_returns_some_for_method_call() {
    let am = MockApiMap::always_some("self.base().foo()");
    let result = am.map_method_call(
        &InferredType::Class("Node".into()),
        "foo",
        &[],
    );
    assert!(result.is_some());
}

#[test]
fn test_mock_returns_none_for_method_call() {
    let am = MockApiMap::always_none();
    assert!(am.map_method_call(
        &InferredType::Class("Node".into()),
        "take_damage",
        &[],
    ).is_none());
}
