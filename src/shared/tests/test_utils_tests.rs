use super::*;

#[test]
fn test_utils_span_sets_line_and_col() {
    let s = span(5, 12);
    assert_eq!(s.line, 5);
    assert_eq!(s.col, 12);
}

#[test]
fn test_utils_span_file_is_test_gd() {
    let s = span(1, 1);
    assert_eq!(s.file, PathBuf::from("test.gd"));
}

#[test]
fn test_utils_span_len_is_one() {
    let s = span(3, 7);
    assert_eq!(s.len, 1);
}

#[test]
fn test_utils_err_creates_error_diagnostic() {
    let d = err("something went wrong");
    assert!(d.is_error());
    assert_eq!(d.message, "something went wrong");
}

#[test]
fn test_utils_assert_error_count_passes_on_correct_count() {
    let mut bag = DiagnosticBag::new();
    bag.push(Diagnostic::error("e1", span(1, 1)));
    bag.push(Diagnostic::error("e2", span(1, 1)));
    assert_error_count(&bag, 2);
}

#[test]
#[should_panic]
fn test_utils_assert_error_count_panics_on_wrong_count() {
    let mut bag = DiagnosticBag::new();
    bag.push(Diagnostic::error("e", span(1, 1)));
    assert_error_count(&bag, 99);
}

#[test]
fn test_utils_assert_has_error_passes_on_matching_message() {
    let mut bag = DiagnosticBag::new();
    bag.push(Diagnostic::error("undefined variable 'x'", span(1, 1)));
    assert_has_error(&bag, "undefined variable");
}

#[test]
fn test_utils_assert_has_error_matches_partial_substring() {
    let mut bag = DiagnosticBag::new();
    bag.push(Diagnostic::error("type mismatch: expected int, got float", span(1, 1)));
    assert_has_error(&bag, "type mismatch");
    assert_has_error(&bag, "expected int");
    assert_has_error(&bag, "got float");
}

#[test]
#[should_panic]
fn test_utils_assert_has_error_panics_when_no_match() {
    let mut bag = DiagnosticBag::new();
    bag.push(Diagnostic::error("unrelated error", span(1, 1)));
    assert_has_error(&bag, "undefined variable");
}

#[test]
#[should_panic]
fn test_utils_assert_has_error_panics_on_empty_bag() {
    let bag = DiagnosticBag::new();
    assert_has_error(&bag, "anything");
}

#[test]
#[should_panic]
fn test_utils_assert_has_error_panics_when_only_warnings_match() {
    // Only errors count — warnings do NOT satisfy assert_has_error
    let mut bag = DiagnosticBag::new();
    bag.push(Diagnostic::warning("warning: undefined variable", span(1, 1)));
    assert_has_error(&bag, "undefined variable");
}
