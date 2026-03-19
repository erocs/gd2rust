use super::*;

fn make_error(msg: &str) -> Diagnostic { Diagnostic::error(msg, span(1, 1)) }
fn make_warning(msg: &str) -> Diagnostic { Diagnostic::warning(msg, span(1, 1)) }
fn make_note(msg: &str) -> Diagnostic { Diagnostic::note(msg, span(1, 1)) }

// ── construction ─────────────────────────────────────────────────────────

#[test]
fn test_bag_new_is_empty() {
    let bag = DiagnosticBag::new();
    assert!(!bag.has_errors());
    assert_eq!(bag.error_count(), 0);
}

#[test]
fn test_bag_default_is_empty() {
    let bag = DiagnosticBag::default();
    assert!(!bag.has_errors());
    assert_eq!(bag.error_count(), 0);
}

// ── push ─────────────────────────────────────────────────────────────────

#[test]
fn test_bag_push_error_triggers_has_errors() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("e"));
    assert!(bag.has_errors());
}

#[test]
fn test_bag_push_warning_does_not_trigger_has_errors() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_warning("w"));
    assert!(!bag.has_errors());
}

#[test]
fn test_bag_push_note_does_not_trigger_has_errors() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_note("n"));
    assert!(!bag.has_errors());
}

#[test]
fn test_bag_push_multiple_errors_accumulate() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("e1"));
    bag.push(make_error("e2"));
    bag.push(make_error("e3"));
    assert_eq!(bag.error_count(), 3);
}

#[test]
fn test_bag_push_mixed_levels_only_errors_counted() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("e1"));
    bag.push(make_error("e2"));
    bag.push(make_warning("w1"));
    bag.push(make_note("n1"));
    assert_eq!(bag.error_count(), 2);
}

// ── extend ───────────────────────────────────────────────────────────────

#[test]
fn test_bag_extend_adds_multiple() {
    let mut bag = DiagnosticBag::new();
    bag.extend(vec![make_error("e1"), make_error("e2"), make_warning("w1")]);
    assert_eq!(bag.error_count(), 2);
    assert!(bag.has_errors());
}

#[test]
fn test_bag_extend_empty_iter_is_noop() {
    let mut bag = DiagnosticBag::new();
    bag.extend(std::iter::empty::<Diagnostic>());
    assert!(!bag.has_errors());
    assert_eq!(bag.error_count(), 0);
}

#[test]
fn test_bag_extend_vec_of_warnings() {
    let mut bag = DiagnosticBag::new();
    bag.extend(vec![make_warning("w1"), make_warning("w2")]);
    assert!(!bag.has_errors());
    assert_eq!(bag.warnings().count(), 2);
}

// ── errors() iterator ────────────────────────────────────────────────────

#[test]
fn test_bag_errors_returns_only_errors() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("err1"));
    bag.push(make_warning("w1"));
    bag.push(make_note("n1"));
    let errors: Vec<_> = bag.errors().collect();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].is_error());
    assert_eq!(errors[0].message, "err1");
}

#[test]
fn test_bag_errors_empty_when_no_errors() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_warning("w"));
    assert_eq!(bag.errors().count(), 0);
}

#[test]
fn test_bag_errors_preserves_insertion_order() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("first"));
    bag.push(make_error("second"));
    bag.push(make_error("third"));
    let msgs: Vec<_> = bag.errors().map(|d| d.message.as_str()).collect();
    assert_eq!(msgs, ["first", "second", "third"]);
}

// ── warnings() iterator ──────────────────────────────────────────────────

#[test]
fn test_bag_warnings_returns_only_warnings() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("err"));
    bag.push(make_warning("w1"));
    bag.push(make_warning("w2"));
    bag.push(make_note("n1"));
    let warnings: Vec<_> = bag.warnings().collect();
    assert_eq!(warnings.len(), 2);
    assert!(warnings.iter().all(|d| d.is_warning()));
}

#[test]
fn test_bag_warnings_empty_when_no_warnings() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("e"));
    assert_eq!(bag.warnings().count(), 0);
}

// ── error_count ──────────────────────────────────────────────────────────

#[test]
fn test_bag_error_count_zero_initially() {
    let bag = DiagnosticBag::new();
    assert_eq!(bag.error_count(), 0);
}

#[test]
fn test_bag_error_count_increments_per_error() {
    let mut bag = DiagnosticBag::new();
    assert_eq!(bag.error_count(), 0);
    bag.push(make_error("e1"));
    assert_eq!(bag.error_count(), 1);
    bag.push(make_warning("w1"));
    assert_eq!(bag.error_count(), 1); // warning doesn't increment
    bag.push(make_error("e2"));
    assert_eq!(bag.error_count(), 2);
}

// ── has_errors ───────────────────────────────────────────────────────────

#[test]
fn test_bag_has_errors_false_initially() {
    assert!(!DiagnosticBag::new().has_errors());
}

#[test]
fn test_bag_has_errors_false_with_only_warnings() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_warning("w1"));
    bag.push(make_warning("w2"));
    assert!(!bag.has_errors());
}

#[test]
fn test_bag_has_errors_false_with_only_notes() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_note("n1"));
    assert!(!bag.has_errors());
}

#[test]
fn test_bag_has_errors_true_with_one_error() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("oops"));
    assert!(bag.has_errors());
}

// ── into_vec ─────────────────────────────────────────────────────────────

#[test]
fn test_bag_into_vec_returns_all_diagnostics() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("e"));
    bag.push(make_warning("w"));
    bag.push(make_note("n"));
    let all = bag.into_vec();
    assert_eq!(all.len(), 3);
}

#[test]
fn test_bag_into_vec_empty_bag() {
    let bag = DiagnosticBag::new();
    let all = bag.into_vec();
    assert!(all.is_empty());
}

#[test]
fn test_bag_into_vec_preserves_all_levels() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("e1"));
    bag.push(make_error("e2"));
    bag.push(make_warning("w1"));
    let all = bag.into_vec();
    let errors = all.iter().filter(|d| d.is_error()).count();
    let warnings = all.iter().filter(|d| d.is_warning()).count();
    assert_eq!(errors, 2);
    assert_eq!(warnings, 1);
}

#[test]
fn test_bag_into_vec_preserves_insertion_order() {
    let mut bag = DiagnosticBag::new();
    bag.push(make_error("alpha"));
    bag.push(make_warning("beta"));
    bag.push(make_note("gamma"));
    let all = bag.into_vec();
    assert_eq!(all[0].message, "alpha");
    assert_eq!(all[1].message, "beta");
    assert_eq!(all[2].message, "gamma");
}
