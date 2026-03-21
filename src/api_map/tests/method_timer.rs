use super::*;

fn timer() -> InferredType {
    InferredType::Class("Timer".into())
}

// ── Timer::start ─────────────────────────────────────────────────────────────

#[test]
fn test_timer_start_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&timer(), "start", &[InferredType::Float]).is_some());
}

#[test]
fn test_timer_start_expression_contains_start() {
    let r = RustGdextApiMap.map_method_call(&timer(), "start", &[InferredType::Float]).unwrap();
    assert!(r.expression.contains("start"), "expected 'start' in: {:?}", r.expression);
}

#[test]
fn test_timer_start_expression_passes_wait_time_arg() {
    let r = RustGdextApiMap.map_method_call(&timer(), "start", &[InferredType::Float]).unwrap();
    assert!(
        r.expression.contains("{0}") || r.expression.contains("wait_time"),
        "expected arg placeholder in: {:?}", r.expression
    );
}

// ── Timer::stop ──────────────────────────────────────────────────────────────

#[test]
fn test_timer_stop_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&timer(), "stop", &[]).is_some());
}

#[test]
fn test_timer_stop_expression_contains_stop() {
    let r = RustGdextApiMap.map_method_call(&timer(), "stop", &[]).unwrap();
    assert!(r.expression.contains("stop"), "expected 'stop' in: {:?}", r.expression);
}

// ── Timer::is_stopped ────────────────────────────────────────────────────────

#[test]
fn test_timer_is_stopped_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&timer(), "is_stopped", &[]).is_some());
}

#[test]
fn test_timer_is_stopped_expression_contains_is_stopped() {
    let r = RustGdextApiMap.map_method_call(&timer(), "is_stopped", &[]).unwrap();
    assert!(r.expression.contains("is_stopped"), "expected 'is_stopped' in: {:?}", r.expression);
}
