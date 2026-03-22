use super::*;

fn gstr() -> InferredType { InferredType::GdString }
fn int() -> InferredType { InferredType::Int }

// ── to_float ─────────────────────────────────────────────────────────────────

#[test]
fn test_string_to_float_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "to_float", &[]).is_some());
}

#[test]
fn test_string_to_float_expression_contains_to_float() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "to_float", &[]).unwrap();
    assert!(
        r.expression.contains("to_float"),
        "expected 'to_float' in: {:?}", r.expression
    );
}

// ── repeat ───────────────────────────────────────────────────────────────────

#[test]
fn test_string_repeat_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "repeat", &[int()]).is_some());
}

#[test]
fn test_string_repeat_expression_contains_repeat() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "repeat", &[int()]).unwrap();
    assert!(
        r.expression.contains("repeat"),
        "expected 'repeat' in: {:?}", r.expression
    );
}

#[test]
fn test_string_repeat_expression_passes_arg() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "repeat", &[int()]).unwrap();
    assert!(
        r.expression.contains("{0}"),
        "expected '{{0}}' in: {:?}", r.expression
    );
}

// ── substr ───────────────────────────────────────────────────────────────────

#[test]
fn test_string_substr_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "substr", &[int(), int()]).is_some());
}

#[test]
fn test_string_substr_expression_contains_substr() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "substr", &[int(), int()]).unwrap();
    assert!(
        r.expression.contains("substr"),
        "expected 'substr' in: {:?}", r.expression
    );
}

// ── trim_prefix ──────────────────────────────────────────────────────────────

#[test]
fn test_string_trim_prefix_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "trim_prefix", &[gstr()]).is_some());
}

#[test]
fn test_string_trim_prefix_expression_contains_trim_prefix() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "trim_prefix", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("trim_prefix"),
        "expected 'trim_prefix' in: {:?}", r.expression
    );
}

// ── trim_suffix ──────────────────────────────────────────────────────────────

#[test]
fn test_string_trim_suffix_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "trim_suffix", &[gstr()]).is_some());
}

#[test]
fn test_string_trim_suffix_expression_contains_trim_suffix() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "trim_suffix", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("trim_suffix"),
        "expected 'trim_suffix' in: {:?}", r.expression
    );
}

// ── split_floats ─────────────────────────────────────────────────────────────

#[test]
fn test_string_split_floats_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "split_floats", &[gstr()]).is_some());
}

#[test]
fn test_string_split_floats_expression_contains_split_floats() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "split_floats", &[gstr()]).unwrap();
    assert!(
        r.expression.contains("split_floats"),
        "expected 'split_floats' in: {:?}", r.expression
    );
}

// ── format — no gdext equivalent, must emit a comment stub ───────────────────

#[test]
fn test_string_format_returns_some() {
    // format() has no direct gdext equivalent — must return Some with a comment
    assert!(RustGdextApiMap.map_method_call(&gstr(), "format", &[InferredType::Variant]).is_some());
}

#[test]
fn test_string_format_expression_is_comment() {
    let r = RustGdextApiMap.map_method_call(&gstr(), "format", &[InferredType::Variant]).unwrap();
    assert!(
        r.expression.contains("//") || r.expression.contains("/*"),
        "expected a comment stub for format(), got: {:?}", r.expression
    );
}

// ── pad_zeros — comment hint ──────────────────────────────────────────────────

#[test]
fn test_string_pad_zeros_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "pad_zeros", &[int()]).is_some());
}

// ── pad_decimals — comment hint ───────────────────────────────────────────────

#[test]
fn test_string_pad_decimals_returns_some() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "pad_decimals", &[int()]).is_some());
}

// ── sanity: truly unknown string method still returns None ───────────────────

#[test]
fn test_string_unknown_method_returns_none() {
    assert!(RustGdextApiMap.map_method_call(&gstr(), "xyzzy_not_a_method", &[]).is_none());
}
