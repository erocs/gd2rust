use super::*;

#[test]
fn test_rust_gdext_type_map_usable_as_box_dyn_type_map() {
    let tm: Box<dyn TypeMap> = Box::new(RustGdextTypeMap);
    assert_eq!(tm.map_type(&InferredType::Int), "i64");
}

#[test]
fn test_type_map_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<RustGdextTypeMap>();
}

#[test]
fn test_type_map_is_sync() {
    fn assert_sync<T: Sync>() {}
    assert_sync::<RustGdextTypeMap>();
}

#[test]
fn test_box_dyn_type_map_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Box<dyn TypeMap>>();
}

#[test]
fn test_mock_type_map_usable_as_box_dyn_type_map() {
    let tm: Box<dyn TypeMap> = Box::new(MockTypeMap::fixed("i64"));
    assert_eq!(tm.map_type(&InferredType::Float), "i64");
}
