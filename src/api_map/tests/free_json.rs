use super::*;

fn json_class() -> InferredType { InferredType::Class("JSON".into()) }
fn gstr() -> InferredType { InferredType::GdString }

// ── JSON.parse ────────────────────────────────────────────────────────────────

#[test]
fn test_json_parse_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&json_class(), "parse", &[gstr()]).is_some());
}

#[test]
fn test_json_parse_expression_contains_json_singleton() {
    let r = RustGdextApiMap.map_method_call(&json_class(), "parse", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("Json") || r.expression.contains("JSON"),
        "expected 'Json' or 'JSON' singleton in parse() mapping: {:?}", r.expression
    );
}

#[test]
fn test_json_parse_expression_contains_parse() {
    let r = RustGdextApiMap.map_method_call(&json_class(), "parse", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("parse"),
        "expected 'parse' in JSON parse() mapping: {:?}", r.expression
    );
}

// ── JSON.stringify ────────────────────────────────────────────────────────────

#[test]
fn test_json_stringify_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&json_class(), "stringify", &[InferredType::Variant]).is_some());
}

#[test]
fn test_json_stringify_expression_contains_stringify() {
    let r = RustGdextApiMap.map_method_call(&json_class(), "stringify", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("stringify"),
        "expected 'stringify' in JSON stringify() mapping: {:?}", r.expression
    );
}

#[test]
fn test_json_stringify_expression_contains_json_singleton() {
    let r = RustGdextApiMap.map_method_call(&json_class(), "stringify", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("Json") || r.expression.contains("JSON"),
        "expected 'Json' or 'JSON' singleton in stringify() mapping: {:?}", r.expression
    );
}
