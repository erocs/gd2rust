use super::*;

// ── constructors ─────────────────────────────────────────────────────────

#[test]
fn test_diagnostic_error_level() {
    let d = Diagnostic::error("oops", span(1, 1));
    assert_eq!(d.level, DiagnosticLevel::Error);
}

#[test]
fn test_diagnostic_error_message() {
    let d = Diagnostic::error("undefined variable", span(1, 1));
    assert_eq!(d.message, "undefined variable");
}

#[test]
fn test_diagnostic_error_no_hint_by_default() {
    let d = Diagnostic::error("e", span(1, 1));
    assert!(d.hint.is_none());
}

#[test]
fn test_diagnostic_warning_level() {
    let d = Diagnostic::warning("unused variable", span(2, 3));
    assert_eq!(d.level, DiagnosticLevel::Warning);
}

#[test]
fn test_diagnostic_warning_message() {
    let d = Diagnostic::warning("unused variable", span(2, 3));
    assert_eq!(d.message, "unused variable");
}

#[test]
fn test_diagnostic_warning_no_hint_by_default() {
    let d = Diagnostic::warning("w", span(1, 1));
    assert!(d.hint.is_none());
}

#[test]
fn test_diagnostic_note_level() {
    let d = Diagnostic::note("see definition here", span(5, 1));
    assert_eq!(d.level, DiagnosticLevel::Note);
}

#[test]
fn test_diagnostic_note_message() {
    let d = Diagnostic::note("fyi", span(1, 1));
    assert_eq!(d.message, "fyi");
}

#[test]
fn test_diagnostic_note_no_hint_by_default() {
    let d = Diagnostic::note("n", span(1, 1));
    assert!(d.hint.is_none());
}

// ── span storage ─────────────────────────────────────────────────────────

#[test]
fn test_diagnostic_error_stores_span() {
    let sp = span(7, 3);
    let d = Diagnostic::error("x", sp.clone());
    assert_eq!(d.span, sp);
}

#[test]
fn test_diagnostic_warning_stores_span() {
    let sp = span(12, 8);
    let d = Diagnostic::warning("x", sp.clone());
    assert_eq!(d.span, sp);
}

// ── with_hint ────────────────────────────────────────────────────────────

#[test]
fn test_diagnostic_with_hint_sets_hint() {
    let d = Diagnostic::error("bad syntax", span(1, 1))
        .with_hint("try adding a colon");
    assert_eq!(d.hint, Some("try adding a colon".to_string()));
}

#[test]
fn test_diagnostic_with_hint_accepts_string() {
    let d = Diagnostic::error("e", span(1, 1))
        .with_hint(String::from("owned hint"));
    assert_eq!(d.hint, Some("owned hint".to_string()));
}

#[test]
fn test_diagnostic_with_hint_preserves_level() {
    let d = Diagnostic::warning("slow", span(1, 1))
        .with_hint("use faster API");
    assert_eq!(d.level, DiagnosticLevel::Warning);
}

#[test]
fn test_diagnostic_with_hint_preserves_message() {
    let d = Diagnostic::error("undefined type", span(1, 1))
        .with_hint("did you mean 'int'?");
    assert_eq!(d.message, "undefined type");
}

#[test]
fn test_diagnostic_with_hint_preserves_span() {
    let sp = span(3, 9);
    let d = Diagnostic::error("e", sp.clone()).with_hint("h");
    assert_eq!(d.span, sp);
}

// ── is_error / is_warning ────────────────────────────────────────────────

#[test]
fn test_diagnostic_is_error_true_for_error() {
    let d = Diagnostic::error("x", span(1, 1));
    assert!(d.is_error());
}

#[test]
fn test_diagnostic_is_error_false_for_warning() {
    let d = Diagnostic::warning("x", span(1, 1));
    assert!(!d.is_error());
}

#[test]
fn test_diagnostic_is_error_false_for_note() {
    let d = Diagnostic::note("x", span(1, 1));
    assert!(!d.is_error());
}

#[test]
fn test_diagnostic_is_warning_true_for_warning() {
    let d = Diagnostic::warning("x", span(1, 1));
    assert!(d.is_warning());
}

#[test]
fn test_diagnostic_is_warning_false_for_error() {
    let d = Diagnostic::error("x", span(1, 1));
    assert!(!d.is_warning());
}

#[test]
fn test_diagnostic_is_warning_false_for_note() {
    let d = Diagnostic::note("x", span(1, 1));
    assert!(!d.is_warning());
}

// ── message accepts Into<String> ─────────────────────────────────────────

#[test]
fn test_diagnostic_message_from_str_literal() {
    let _d = Diagnostic::error("literal", span(1, 1));
}

#[test]
fn test_diagnostic_message_from_owned_string() {
    let msg = String::from("owned string");
    let _d = Diagnostic::error(msg, span(1, 1));
}

// ── Clone / PartialEq ────────────────────────────────────────────────────

#[test]
fn test_diagnostic_clone_eq() {
    let d = Diagnostic::error("e", span(2, 4)).with_hint("h");
    assert_eq!(d.clone(), d);
}

#[test]
fn test_diagnostic_eq_same_fields() {
    let sp = span(1, 1);
    let a = Diagnostic::error("msg", sp.clone());
    let b = Diagnostic::error("msg", sp.clone());
    assert_eq!(a, b);
}

#[test]
fn test_diagnostic_neq_different_message() {
    let a = Diagnostic::error("one", span(1, 1));
    let b = Diagnostic::error("two", span(1, 1));
    assert_ne!(a, b);
}

#[test]
fn test_diagnostic_neq_different_level() {
    let a = Diagnostic::error("x", span(1, 1));
    let b = Diagnostic::warning("x", span(1, 1));
    assert_ne!(a, b);
}

#[test]
fn test_diagnostic_neq_hint_vs_no_hint() {
    let a = Diagnostic::error("e", span(1, 1));
    let b = Diagnostic::error("e", span(1, 1)).with_hint("h");
    assert_ne!(a, b);
}
