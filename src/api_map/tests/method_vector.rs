use super::*;

fn v2() -> InferredType { InferredType::Vector2 }
fn v3() -> InferredType { InferredType::Vector3 }

#[test]
fn test_vector2_normalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "normalized", &[]).is_some());
}

#[test]
fn test_vector2_normalized_contains_method_call() {
    let r = RustGdextApiMap.map_method_call(&v2(), "normalized", &[]).unwrap();
    assert!(
        r.expression.contains("normalized"),
        "expected 'normalized' in: {:?}", r.expression
    );
}

#[test]
fn test_vector2_length_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "length", &[]).is_some());
}

#[test]
fn test_vector2_length_contains_method_call() {
    let r = RustGdextApiMap.map_method_call(&v2(), "length", &[]).unwrap();
    assert!(
        r.expression.contains("length"),
        "expected 'length' in: {:?}", r.expression
    );
}

#[test]
fn test_vector2_dot_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "dot", &[v2()]).is_some());
}

#[test]
fn test_vector2_dot_contains_method_call() {
    let r = RustGdextApiMap.map_method_call(&v2(), "dot", &[v2()]).unwrap();
    assert!(
        r.expression.contains("dot"),
        "expected 'dot' in: {:?}", r.expression
    );
}

#[test]
fn test_vector3_normalized_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "normalized", &[]).is_some());
}

#[test]
fn test_vector3_cross_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "cross", &[v3()]).is_some());
}

#[test]
fn test_vector3_cross_contains_cross() {
    let r = RustGdextApiMap.map_method_call(&v3(), "cross", &[v3()]).unwrap();
    assert!(
        r.expression.contains("cross"),
        "expected 'cross' in: {:?}", r.expression
    );
}

#[test]
fn test_vector2_lerp_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "lerp", &[v2(), InferredType::Float]).is_some());
}

#[test]
fn test_vector2_distance_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "distance_to", &[v2()]).is_some());
}

#[test]
fn test_vector2_angle_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "angle", &[]).is_some());
}

#[test]
fn test_vector2_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "abs", &[]).is_some());
}

#[test]
fn test_vector2_length_squared_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "length_squared", &[]).is_some());
}
