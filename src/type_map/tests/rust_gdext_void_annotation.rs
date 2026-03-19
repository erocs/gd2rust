use super::*;

#[test]
fn test_map_void_returns_none() {
    // Rust omits the return annotation entirely for void functions
    assert_eq!(RustGdextTypeMap.map_void(), None);
}

#[test]
fn test_map_void_none_means_no_arrow_annotation() {
    // Contract: codegen checks map_void().is_none() to skip emitting `->`
    let result = RustGdextTypeMap.map_void();
    assert!(result.is_none(), "expected 'is_none()' in:\n{:?}", result);
}
