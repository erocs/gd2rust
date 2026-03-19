use super::*;

#[test]
fn test_error_recovery_missing_colon_has_errors() {
    let (_, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
}

#[test]
fn test_error_recovery_missing_colon_still_produces_func() {
    let (file, _) = parse_recover("func f()\n    pass\n");
    assert_eq!(file.items.len(), 1);
    assert!(file.items[0].as_func().is_some());
}

#[test]
fn test_error_recovery_multiple_items_partial_parse() {
    // First func is malformed; second func should still appear
    let (file, errs) = parse_recover(
        "func bad()\n    pass\nfunc good():\n    pass\n",
    );
    assert!(!errs.is_empty());
    // At least one item recovered
    assert!(!file.items.is_empty());
}

#[test]
fn test_error_recovery_never_panics_on_garbage() {
    let (file, errs) = parse_recover("@@@@##!!\n");
    // Should not panic; errors expected
    let _ = (file, errs);
}

#[test]
fn test_error_recovery_empty_func_body_error() {
    // A func with no body at all (no indent, no pass)
    let (_, errs) = parse_recover("func f():\n");
    assert!(!errs.is_empty());
}

#[test]
fn test_error_recovery_unmatched_open_paren_has_errors() {
    let (_, errs) = parse_recover("func f():\n    var x = (1 + 2\n");
    assert!(!errs.is_empty());
}

#[test]
fn test_error_recovery_unmatched_open_paren_returns_file_with_func() {
    let (file, _) = parse_recover("func f():\n    var x = (1 + 2\n");
    assert_eq!(file.items.len(), 1);
    assert!(file.items[0].as_func().is_some());
}

#[test]
fn test_error_recovery_incomplete_if_has_errors() {
    // if with no condition — syntax error
    let (_, errs) = parse_recover("func f():\n    if\n");
    assert!(!errs.is_empty());
}

#[test]
fn test_error_recovery_incomplete_while_has_errors() {
    // while with no condition — syntax error
    let (_, errs) = parse_recover("func f():\n    while\n");
    assert!(!errs.is_empty());
}

#[test]
fn test_error_recovery_invalid_indentation_in_func_has_errors() {
    // Dedenting to an intermediate level that doesn't match any outer level
    let (_, errs) = parse_recover("func f():\n    pass\n  pass\n");
    assert!(!errs.is_empty());
}
