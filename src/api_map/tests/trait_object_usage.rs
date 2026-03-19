use super::*;

#[test]
fn test_rust_gdext_api_map_usable_as_box_dyn_api_map() {
    let am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
    let result = am.map_free_call("abs", &[InferredType::Float]);
    assert!(result.is_some());
}

#[test]
fn test_api_map_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<RustGdextApiMap>();
}

#[test]
fn test_api_map_is_sync() {
    fn assert_sync<T: Sync>() {}
    assert_sync::<RustGdextApiMap>();
}

#[test]
fn test_box_dyn_api_map_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Box<dyn ApiMap>>();
}

#[test]
fn test_mock_api_map_usable_as_box_dyn_api_map() {
    let am: Box<dyn ApiMap> = Box::new(MockApiMap::always_some("result"));
    let result = am.map_free_call("anything", &[]);
    assert!(result.is_some());
}

#[test]
fn test_box_dyn_api_map_method_call_works() {
    let am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
    let result = am.map_method_call(
        &InferredType::Class("Input".into()),
        "is_action_pressed",
        &[InferredType::GdString],
    );
    assert!(result.is_some());
}
