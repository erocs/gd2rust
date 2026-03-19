use super::*;

#[test]
fn test_map_class_delegates_to_map_type() {
    // map_class must call map_type with InferredType::Class(name)
    let tm = MockTypeMap::fixed("Gd<Node>");
    assert_eq!(tm.map_class("Node"), "Gd<Node>");
}

#[test]
fn test_map_optional_delegates_to_map_type() {
    let tm = MockTypeMap::fixed("Option<i64>");
    assert_eq!(
        tm.map_optional(&InferredType::Int),
        "Option<i64>"
    );
}

#[test]
fn test_map_variant_delegates_to_map_type() {
    let tm = MockTypeMap::fixed("Variant");
    assert_eq!(tm.map_variant(), "Variant");
}

#[test]
fn test_map_typed_array_delegates_to_map_type() {
    let tm = MockTypeMap::fixed("Array<i64>");
    assert_eq!(tm.map_typed_array(&InferredType::Int), "Array<i64>");
}

#[test]
fn test_map_void_returns_none_when_map_type_returns_empty_string() {
    // Default map_void: if map_type(&Void) == "" => return None
    let tm = MockTypeMap::fixed("");
    assert_eq!(tm.map_void(), None);
}

#[test]
fn test_map_void_returns_some_when_map_type_returns_nonempty() {
    // Default map_void: if map_type(&Void) == "void" => return Some("void")
    // (e.g. a C# backend mock)
    let tm = MockTypeMap::fixed("void");
    assert_eq!(tm.map_void(), Some("void".to_string()));
}

#[test]
fn test_map_void_some_string_matches_map_type_output() {
    let tm = MockTypeMap::fixed("unit");
    assert_eq!(tm.map_void(), Some("unit".to_string()));
}
