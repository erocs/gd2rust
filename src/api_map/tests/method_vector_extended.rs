use super::*;

fn v2() -> InferredType { InferredType::Vector2 }
fn v3() -> InferredType { InferredType::Vector3 }
fn float() -> InferredType { InferredType::Float }

// ── angle_to ─────────────────────────────────────────────────────────────────

#[test]
fn test_vector2_angle_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "angle_to", &[v2()]).is_some());
}

#[test]
fn test_vector2_angle_to_expression_contains_angle_to() {
    let r = RustGdextApiMap.map_method_call(&v2(), "angle_to", &[v2()]).unwrap();
    assert!(
        r.expression.contains("angle_to"),
        "expected 'angle_to' in: {:?}", r.expression
    );
}

#[test]
fn test_vector3_angle_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "angle_to", &[v3()]).is_some());
}

// ── direction_to ─────────────────────────────────────────────────────────────

#[test]
fn test_vector2_direction_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "direction_to", &[v2()]).is_some());
}

#[test]
fn test_vector2_direction_to_expression_contains_direction_to() {
    let r = RustGdextApiMap.map_method_call(&v2(), "direction_to", &[v2()]).unwrap();
    assert!(
        r.expression.contains("direction_to"),
        "expected 'direction_to' in: {:?}", r.expression
    );
}

#[test]
fn test_vector3_direction_to_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "direction_to", &[v3()]).is_some());
}

// ── move_toward ──────────────────────────────────────────────────────────────

#[test]
fn test_vector2_move_toward_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "move_toward", &[v2(), float()]).is_some());
}

#[test]
fn test_vector2_move_toward_expression_contains_move_toward() {
    let r = RustGdextApiMap.map_method_call(&v2(), "move_toward", &[v2(), float()]).unwrap();
    assert!(
        r.expression.contains("move_toward"),
        "expected 'move_toward' in: {:?}", r.expression
    );
}

#[test]
fn test_vector3_move_toward_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "move_toward", &[v3(), float()]).is_some());
}

// ── bounce ───────────────────────────────────────────────────────────────────

#[test]
fn test_vector2_bounce_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "bounce", &[v2()]).is_some());
}

#[test]
fn test_vector2_bounce_expression_contains_bounce() {
    let r = RustGdextApiMap.map_method_call(&v2(), "bounce", &[v2()]).unwrap();
    assert!(
        r.expression.contains("bounce"),
        "expected 'bounce' in: {:?}", r.expression
    );
}

// ── reflect ──────────────────────────────────────────────────────────────────

#[test]
fn test_vector2_reflect_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "reflect", &[v2()]).is_some());
}

#[test]
fn test_vector2_reflect_expression_contains_reflect() {
    let r = RustGdextApiMap.map_method_call(&v2(), "reflect", &[v2()]).unwrap();
    assert!(
        r.expression.contains("reflect"),
        "expected 'reflect' in: {:?}", r.expression
    );
}

// ── project ──────────────────────────────────────────────────────────────────

#[test]
fn test_vector3_project_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "project", &[v3()]).is_some());
}

#[test]
fn test_vector3_project_expression_contains_project() {
    let r = RustGdextApiMap.map_method_call(&v3(), "project", &[v3()]).unwrap();
    assert!(
        r.expression.contains("project"),
        "expected 'project' in: {:?}", r.expression
    );
}

// ── slide ─────────────────────────────────────────────────────────────────────

#[test]
fn test_vector2_slide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v2(), "slide", &[v2()]).is_some());
}

#[test]
fn test_vector2_slide_expression_contains_slide() {
    let r = RustGdextApiMap.map_method_call(&v2(), "slide", &[v2()]).unwrap();
    assert!(
        r.expression.contains("slide"),
        "expected 'slide' in: {:?}", r.expression
    );
}

#[test]
fn test_vector3_slide_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&v3(), "slide", &[v3()]).is_some());
}
