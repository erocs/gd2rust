use super::*;

#[test]
fn test_parse_error_debug() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    let _ = format!("{:?}", errs[0]);
}

#[test]
fn test_parse_error_clone() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    let cloned = errs[0].clone();
    assert_eq!(errs[0], cloned);
}

#[test]
fn test_parse_error_partial_eq() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert_eq!(errs[0], errs[0].clone());
}

#[test]
fn test_parse_error_message_nonempty() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert!(!errs[0].message.is_empty());
}

#[test]
fn test_parse_error_message_contains_expected() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert!(
        errs[0].message.to_lowercase().contains("expected"),
        "error message {:?} should mention 'expected'",
        errs[0].message
    );
}

#[test]
fn test_parse_error_expected_field_nonempty() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert!(!errs[0].expected.is_empty());
}

#[test]
fn test_parse_error_found_field_nonempty() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert!(!errs[0].found.is_empty());
}

#[test]
fn test_parse_error_into_diagnostic_level_is_error() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    let diag = errs[0].clone().into_diagnostic();
    assert_eq!(diag.level, DiagnosticLevel::Error);
}

#[test]
fn test_parse_error_into_diagnostic_message_matches() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    let msg = errs[0].message.clone();
    let diag = errs[0].clone().into_diagnostic();
    assert!(diag.message.contains(&msg) || msg.contains(&diag.message));
}

#[test]
fn test_parse_error_span_has_test_file() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert_eq!(errs[0].span.file, test_file());
}
