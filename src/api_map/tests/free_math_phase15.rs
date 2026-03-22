use super::*;

// ── posmod ────────────────────────────────────────────────────────────────────

#[test]
fn test_posmod_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("posmod", &[InferredType::Int, InferredType::Int])
            .is_some()
    );
}

#[test]
fn test_posmod_expression_contains_rem_euclid() {
    let r = RustGdextApiMap
        .map_free_call("posmod", &[InferredType::Int, InferredType::Int])
        .unwrap();
    assert!(
        r.expression.contains("rem_euclid"),
        "expected 'rem_euclid' in: {:?}", r.expression
    );
}

#[test]
fn test_posmod_no_required_imports() {
    let r = RustGdextApiMap
        .map_free_call("posmod", &[InferredType::Int, InferredType::Int])
        .unwrap();
    assert!(r.required_imports.is_empty(), "posmod should have no imports");
}

// ── move_toward ───────────────────────────────────────────────────────────────

#[test]
fn test_move_toward_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("move_toward", &[InferredType::Float, InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_move_toward_expression_contains_move_toward() {
    let r = RustGdextApiMap
        .map_free_call("move_toward", &[InferredType::Float, InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("move_toward") || r.expression.contains("signum") || r.expression.contains("min"),
        "expected move_toward expansion in: {:?}", r.expression
    );
}

// ── pingpong ──────────────────────────────────────────────────────────────────

#[test]
fn test_pingpong_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("pingpong", &[InferredType::Float, InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_pingpong_expression_is_non_empty() {
    let r = RustGdextApiMap
        .map_free_call("pingpong", &[InferredType::Float, InferredType::Float])
        .unwrap();
    assert!(!r.expression.is_empty(), "pingpong expression must not be empty");
}

// ── cubic_interpolate ─────────────────────────────────────────────────────────

#[test]
fn test_cubic_interpolate_returns_some() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    assert!(RustGdextApiMap.map_free_call("cubic_interpolate", &args).is_some());
}

#[test]
fn test_cubic_interpolate_expression_is_non_empty() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    let r = RustGdextApiMap.map_free_call("cubic_interpolate", &args).unwrap();
    assert!(!r.expression.is_empty(), "cubic_interpolate expression must not be empty");
}

// ── db_to_linear ──────────────────────────────────────────────────────────────

#[test]
fn test_db_to_linear_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("db_to_linear", &[InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_db_to_linear_expression_contains_powf_or_pow() {
    let r = RustGdextApiMap
        .map_free_call("db_to_linear", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("powf") || r.expression.contains("pow") || r.expression.contains("exp"),
        "expected power/exp operation in: {:?}", r.expression
    );
}

#[test]
fn test_db_to_linear_no_required_imports() {
    let r = RustGdextApiMap
        .map_free_call("db_to_linear", &[InferredType::Float])
        .unwrap();
    assert!(r.required_imports.is_empty(), "db_to_linear should have no imports");
}

// ── linear_to_db ──────────────────────────────────────────────────────────────

#[test]
fn test_linear_to_db_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("linear_to_db", &[InferredType::Float])
            .is_some()
    );
}

#[test]
fn test_linear_to_db_expression_contains_log() {
    let r = RustGdextApiMap
        .map_free_call("linear_to_db", &[InferredType::Float])
        .unwrap();
    assert!(
        r.expression.contains("log") || r.expression.contains("ln"),
        "expected log operation in: {:?}", r.expression
    );
}

#[test]
fn test_linear_to_db_no_required_imports() {
    let r = RustGdextApiMap
        .map_free_call("linear_to_db", &[InferredType::Float])
        .unwrap();
    assert!(r.required_imports.is_empty(), "linear_to_db should have no imports");
}

// ── print_verbose ─────────────────────────────────────────────────────────────

#[test]
fn test_print_verbose_returns_some() {
    assert!(
        RustGdextApiMap
            .map_free_call("print_verbose", &[InferredType::GdString])
            .is_some()
    );
}

#[test]
fn test_print_verbose_expression_contains_godot_print() {
    let r = RustGdextApiMap
        .map_free_call("print_verbose", &[InferredType::GdString])
        .unwrap();
    assert!(
        r.expression.contains("godot_print!") || r.expression.contains("godot_print"),
        "expected godot_print in: {:?}", r.expression
    );
}

// ── bezier_interpolate ────────────────────────────────────────────────────────

#[test]
fn test_bezier_interpolate_returns_some() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    assert!(RustGdextApiMap.map_free_call("bezier_interpolate", &args).is_some());
}

#[test]
fn test_bezier_interpolate_expression_is_non_empty() {
    let args = [
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
        InferredType::Float,
    ];
    let r = RustGdextApiMap.map_free_call("bezier_interpolate", &args).unwrap();
    assert!(!r.expression.is_empty(), "bezier_interpolate expression must not be empty");
}
