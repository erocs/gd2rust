use super::*;

fn file_access() -> InferredType { InferredType::Class("FileAccess".into()) }
fn gstr() -> InferredType { InferredType::GdString }
fn int() -> InferredType { InferredType::Int }

// ── open (static class method) ────────────────────────────────────────────────

#[test]
fn test_file_access_open_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&file_access(), "open", &[gstr(), int()]).is_some());
}

#[test]
fn test_file_access_open_expression_contains_open() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "open", &[gstr(), int()]).unwrap();
    assert!(
        r.expression.contains("open"),
        "expected 'open' in: {:?}", r.expression
    );
}

#[test]
fn test_file_access_open_expression_contains_file_access() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "open", &[gstr(), int()]).unwrap();
    assert!(
        r.expression.contains("FileAccess"),
        "expected 'FileAccess' in static open call: {:?}", r.expression
    );
}

// ── get_as_text ───────────────────────────────────────────────────────────────

#[test]
fn test_file_access_get_as_text_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&file_access(), "get_as_text", &[]).is_some());
}

#[test]
fn test_file_access_get_as_text_expression_contains_get_as_text() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "get_as_text", &[]).unwrap();
    assert!(
        r.expression.contains("get_as_text"),
        "expected 'get_as_text' in: {:?}", r.expression
    );
}

// ── store_string ──────────────────────────────────────────────────────────────

#[test]
fn test_file_access_store_string_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&file_access(), "store_string", &[gstr()]).is_some());
}

#[test]
fn test_file_access_store_string_expression_contains_store_string() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "store_string", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("store_string"),
        "expected 'store_string' in: {:?}", r.expression
    );
}

// ── close ─────────────────────────────────────────────────────────────────────

#[test]
fn test_file_access_close_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&file_access(), "close", &[]).is_some());
}

#[test]
fn test_file_access_close_expression_contains_close() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "close", &[]).unwrap();
    assert!(
        r.expression.contains("close"),
        "expected 'close' in: {:?}", r.expression
    );
}

// ── get_line ──────────────────────────────────────────────────────────────────

#[test]
fn test_file_access_get_line_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&file_access(), "get_line", &[]).is_some());
}

#[test]
fn test_file_access_get_line_expression_contains_get_line() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "get_line", &[]).unwrap();
    assert!(
        r.expression.contains("get_line"),
        "expected 'get_line' in: {:?}", r.expression
    );
}

// ── eof_reached ───────────────────────────────────────────────────────────────

#[test]
fn test_file_access_eof_reached_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&file_access(), "eof_reached", &[]).is_some());
}

#[test]
fn test_file_access_eof_reached_expression_contains_eof_reached() {
    let r = RustGdextApiMap.map_method_call(&file_access(), "eof_reached", &[]).unwrap();
    assert!(
        r.expression.contains("eof_reached"),
        "expected 'eof_reached' in: {:?}", r.expression
    );
}
