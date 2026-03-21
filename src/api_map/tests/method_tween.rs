use super::*;

fn tween() -> InferredType {
    InferredType::Class("Tween".into())
}

// ── Tween::tween_property ────────────────────────────────────────────────────

#[test]
fn test_tween_tween_property_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &tween(),
        "tween_property",
        &[
            InferredType::Class("Node".into()),
            InferredType::GdString,
            InferredType::Variant,
            InferredType::Float,
        ],
    ).is_some());
}

#[test]
fn test_tween_tween_property_expression_contains_tween_property() {
    let r = RustGdextApiMap.map_method_call(
        &tween(),
        "tween_property",
        &[
            InferredType::Class("Node".into()),
            InferredType::GdString,
            InferredType::Variant,
            InferredType::Float,
        ],
    ).unwrap();
    assert!(
        r.expression.contains("tween_property"),
        "expected 'tween_property' in: {:?}", r.expression
    );
}

// ── Tween::tween_method ──────────────────────────────────────────────────────

#[test]
fn test_tween_tween_method_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &tween(),
        "tween_method",
        &[
            InferredType::Callable,
            InferredType::Variant,
            InferredType::Variant,
            InferredType::Float,
        ],
    ).is_some());
}

#[test]
fn test_tween_tween_method_expression_contains_tween_method() {
    let r = RustGdextApiMap.map_method_call(
        &tween(),
        "tween_method",
        &[
            InferredType::Callable,
            InferredType::Variant,
            InferredType::Variant,
            InferredType::Float,
        ],
    ).unwrap();
    assert!(
        r.expression.contains("tween_method"),
        "expected 'tween_method' in: {:?}", r.expression
    );
}

// ── Tween::set_parallel ──────────────────────────────────────────────────────

#[test]
fn test_tween_set_parallel_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&tween(), "set_parallel", &[]).is_some());
}

#[test]
fn test_tween_set_parallel_expression_contains_set_parallel() {
    let r = RustGdextApiMap.map_method_call(&tween(), "set_parallel", &[]).unwrap();
    assert!(
        r.expression.contains("set_parallel"),
        "expected 'set_parallel' in: {:?}", r.expression
    );
}

// ── Tween::set_trans ─────────────────────────────────────────────────────────

#[test]
fn test_tween_set_trans_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &tween(),
        "set_trans",
        &[InferredType::Variant],
    ).is_some());
}

#[test]
fn test_tween_set_trans_expression_contains_set_trans() {
    let r = RustGdextApiMap.map_method_call(
        &tween(),
        "set_trans",
        &[InferredType::Variant],
    ).unwrap();
    assert!(r.expression.contains("set_trans"), "expected 'set_trans' in: {:?}", r.expression);
}

// ── Tween::set_ease ──────────────────────────────────────────────────────────

#[test]
fn test_tween_set_ease_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &tween(),
        "set_ease",
        &[InferredType::Variant],
    ).is_some());
}

#[test]
fn test_tween_set_ease_expression_contains_set_ease() {
    let r = RustGdextApiMap.map_method_call(
        &tween(),
        "set_ease",
        &[InferredType::Variant],
    ).unwrap();
    assert!(r.expression.contains("set_ease"), "expected 'set_ease' in: {:?}", r.expression);
}

// ── Tween::kill ──────────────────────────────────────────────────────────────

#[test]
fn test_tween_kill_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&tween(), "kill", &[]).is_some());
}

#[test]
fn test_tween_kill_expression_contains_kill_or_stop() {
    let r = RustGdextApiMap.map_method_call(&tween(), "kill", &[]).unwrap();
    assert!(
        r.expression.contains("kill") || r.expression.contains("stop"),
        "expected 'kill' or 'stop' in: {:?}", r.expression
    );
}
