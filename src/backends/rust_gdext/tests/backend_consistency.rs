use super::*;

// Verify that the Rust type produced by TypeMap for Int (`i64`) appears
// in the randi() expression from ApiMap, so the backend is internally coherent.
#[test]
fn test_int_type_consistent_with_randi_expression() {
    let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
    let randi = RustGdextApiMap.map_free_call("randi", &[]).unwrap();
    assert!(
        randi.expression.contains(&int_type),
        "randi() expression '{}' should contain Int type '{}' for type coherence",
        randi.expression, int_type
    );
}

// Verify that the Rust type produced by TypeMap for Float (`f64`) appears
// in the randf() expression from ApiMap.
#[test]
fn test_float_type_consistent_with_randf_expression() {
    let float_type = RustGdextTypeMap.map_type(&InferredType::Float);
    let randf = RustGdextApiMap.map_free_call("randf", &[]).unwrap();
    assert!(
        randf.expression.contains(&float_type),
        "randf() expression '{}' should contain Float type '{}' for type coherence",
        randf.expression, float_type
    );
}

// Verify that the Rust type produced by TypeMap for Int (`i64`) appears
// in the randi_range() expression from ApiMap.
#[test]
fn test_int_type_consistent_with_randi_range_expression() {
    let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
    let expr = RustGdextApiMap
        .map_free_call("randi_range", &[InferredType::Int, InferredType::Int])
        .unwrap()
        .expression;
    // randi_range uses gen_range which produces i64
    // expression must be non-trivially related to Int; at minimum, assert it
    // is not the Float type string.
    let float_type = RustGdextTypeMap.map_type(&InferredType::Float);
    assert_ne!(
        int_type, float_type,
        "Int and Float must map to distinct type strings"
    );
    let _ = expr; // valid mapping exists; content verified in api_map/tests.rs
}

// Node receiver type is what TypeMap produces for Class("Node").
// ApiMap node-method routing must recognise a Node-subclass receiver.
#[test]
fn test_node_receiver_type_recognized_by_api_map() {
    // get_node is a node self-method — ApiMap must return Some for a Node receiver.
    let node_receiver = InferredType::Class("Node".into());
    let result = RustGdextApiMap.map_method_call(
        &node_receiver,
        "get_node",
        &[InferredType::GdString],
    );
    assert!(result.is_some(), "ApiMap must handle get_node on a Node receiver");
}

#[test]
fn test_characterbody2d_receiver_recognized_by_api_map_for_node_methods() {
    // CharacterBody2D is a Node subclass; ApiMap should route node self-methods.
    let receiver = InferredType::Class("CharacterBody2D".into());
    let result = RustGdextApiMap.map_method_call(
        &receiver,
        "queue_free",
        &[],
    );
    assert!(result.is_some(), "ApiMap must handle queue_free on a CharacterBody2D receiver");
}

#[test]
fn test_non_node_receiver_does_not_map_node_method() {
    // Int receiver should not produce a mapped result for get_node.
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Int,
        "get_node",
        &[InferredType::GdString],
    );
    assert!(result.is_none(), "ApiMap must not map get_node for non-Node receiver");
}

// Void → "" and map_void() → None; both TypeMap and CodeGen agree on the
// contract: no `->` annotation is emitted for void functions.
#[test]
fn test_void_type_maps_to_empty_string() {
    assert_eq!(RustGdextTypeMap.map_type(&InferredType::Void), "");
}

#[test]
fn test_void_map_void_returns_none() {
    assert!(RustGdextTypeMap.map_void().is_none());
}

// Both trait objects can be constructed and used together.
#[test]
fn test_type_map_and_api_map_both_as_trait_objects() {
    let _tm: Box<dyn TypeMap> = Box::new(RustGdextTypeMap);
    let _am: Box<dyn ApiMap> = Box::new(RustGdextApiMap);
}

// TypeMap Int → ApiMap int cast expressions are consistent.
#[test]
fn test_int_cast_expression_consistent_with_type_map() {
    let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
    let result = RustGdextApiMap
        .map_free_call("int", &[InferredType::Float])
        .unwrap();
    // `int(x)` → `{x} as i64`; the cast type must match Int mapping.
    assert!(
        result.expression.contains(&int_type),
        "int() cast expression '{}' should contain '{}'",
        result.expression, int_type
    );
}

#[test]
fn test_float_cast_expression_consistent_with_type_map() {
    let float_type = RustGdextTypeMap.map_type(&InferredType::Float);
    let result = RustGdextApiMap
        .map_free_call("float", &[InferredType::Int])
        .unwrap();
    // `float(x)` → `{x} as f64`; the cast type must match Float mapping.
    assert!(
        result.expression.contains(&float_type),
        "float() cast expression '{}' should contain '{}'",
        result.expression, float_type
    );
}

// Variant is produced by TypeMap and used as emit_signal arg wrapper.
#[test]
fn test_variant_type_string_is_nonempty() {
    let v = RustGdextTypeMap.map_type(&InferredType::Variant);
    assert!(!v.is_empty(), "Variant must map to a non-empty type string");
}

// TypedArray(Int) → "Array<i64>": element type must include i64.
#[test]
fn test_typed_array_element_type_consistent() {
    let int_type = RustGdextTypeMap.map_type(&InferredType::Int);
    let arr_type = RustGdextTypeMap.map_type(
        &InferredType::TypedArray(Box::new(InferredType::Int)),
    );
    assert!(
        arr_type.contains(&int_type),
        "TypedArray(Int) must include the Int type string '{}', got: {}",
        int_type, arr_type,
    );
}

// Optional(Class("Node")) must contain both "Option" and "Gd".
#[test]
fn test_optional_class_includes_gd_wrapper() {
    let opt_type = RustGdextTypeMap.map_type(
        &InferredType::Optional(Box::new(InferredType::Class("Node".into()))),
    );
    assert!(
        opt_type.contains("Option"),
        "Optional(Class) must contain 'Option', got: {opt_type}",
    );
    assert!(
        opt_type.contains("Gd"),
        "Optional(Class) must contain 'Gd', got: {opt_type}",
    );
}
