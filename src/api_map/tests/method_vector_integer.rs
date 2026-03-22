use super::*;

fn v2i() -> InferredType { InferredType::Vector2i }
fn v3i() -> InferredType { InferredType::Vector3i }

// ── Vector2i basic methods ───────────────────────────────────────────────────

#[test]
fn test_vector2i_length_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2i(), "length", &[]).is_some());
}

#[test]
fn test_vector2i_length_expression_contains_length() {
    let r = RustGdextApiMap.map_method_call(&v2i(), "length", &[]).unwrap();
    assert!(
        r.expression.contains("length"),
        "expected 'length' in: {:?}", r.expression
    );
}

#[test]
fn test_vector2i_length_squared_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2i(), "length_squared", &[]).is_some());
}

#[test]
fn test_vector2i_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2i(), "abs", &[]).is_some());
}

#[test]
fn test_vector2i_sign_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2i(), "sign", &[]).is_some());
}

#[test]
fn test_vector2i_dot_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2i(), "dot", &[v2i()]).is_some());
}

// ── Vector3i basic methods ───────────────────────────────────────────────────

#[test]
fn test_vector3i_length_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3i(), "length", &[]).is_some());
}

#[test]
fn test_vector3i_length_expression_contains_length() {
    let r = RustGdextApiMap.map_method_call(&v3i(), "length", &[]).unwrap();
    assert!(
        r.expression.contains("length"),
        "expected 'length' in: {:?}", r.expression
    );
}

#[test]
fn test_vector3i_abs_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3i(), "abs", &[]).is_some());
}

#[test]
fn test_vector3i_sign_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3i(), "sign", &[]).is_some());
}

// ── parity: same method on Vector2 and Vector2i should both map ───────────────

#[test]
fn test_vector2i_methods_map_identically_to_vector2_for_shared_ops() {
    // Both integer and float vectors support abs, sign, length; outputs must be structurally
    // equivalent — both must return Some with the same method name in the expression.
    let float_r  = RustGdextApiMap.map_method_call(&InferredType::Vector2,  "abs", &[]).unwrap();
    let int_r    = RustGdextApiMap.map_method_call(&v2i(), "abs", &[]).unwrap();
    assert!(
        float_r.expression.contains("abs") && int_r.expression.contains("abs"),
        "abs must appear in both Vector2 and Vector2i mappings"
    );
}

// ── uses self substitution ───────────────────────────────────────────────────

#[test]
fn test_vector2i_method_uses_self_substitution() {
    // Vector methods use {self} placeholder, not hardcoded self.base()
    let r = RustGdextApiMap.map_method_call(&v2i(), "length", &[]).unwrap();
    assert!(
        r.expression.contains("{self}"),
        "vector integer method must use '{{self}}' placeholder: {:?}", r.expression
    );
}
