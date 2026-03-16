//! Exhaustive unit tests for `shared` types.
//!
//! Each sub-module below targets one public type. Tests are written
//! against the API specification in `docs/api/shared-types.md` and
//! are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use std::path::PathBuf;
use super::*;
use super::test_utils::*;

// ─────────────────────────────────────────────────────────────────────────────
// Span
// ─────────────────────────────────────────────────────────────────────────────

mod span_tests {
    use super::*;

    #[test]
    fn test_span_new_stores_all_fields() {
        let file = PathBuf::from("src/player.gd");
        let s = Span::new(file.clone(), 3, 7, 12);
        assert_eq!(s.file, file);
        assert_eq!(s.line, 3);
        assert_eq!(s.col, 7);
        assert_eq!(s.len, 12);
    }

    #[test]
    fn test_span_new_line_one_based_minimum() {
        // line and col are 1-based per spec — 1 is the minimum valid value
        let s = Span::new(PathBuf::from("x.gd"), 1, 1, 0);
        assert_eq!(s.line, 1);
        assert_eq!(s.col, 1);
    }

    #[test]
    fn test_span_dummy_is_constructible_and_debuggable() {
        let s = Span::dummy();
        let _ = format!("{s:?}"); // must implement Debug
    }

    #[test]
    fn test_span_dummy_can_be_used_in_diagnostic() {
        // dummy() is required to produce a usable span, not an invalid one
        let _d = Diagnostic::error("test", Span::dummy());
    }

    #[test]
    fn test_span_eq_identical_values() {
        let p = PathBuf::from("a.gd");
        let a = Span::new(p.clone(), 4, 2, 8);
        let b = Span::new(p.clone(), 4, 2, 8);
        assert_eq!(a, b);
    }

    #[test]
    fn test_span_neq_different_line() {
        let p = PathBuf::from("a.gd");
        let a = Span::new(p.clone(), 1, 1, 1);
        let b = Span::new(p.clone(), 2, 1, 1);
        assert_ne!(a, b);
    }

    #[test]
    fn test_span_neq_different_col() {
        let p = PathBuf::from("a.gd");
        let a = Span::new(p.clone(), 1, 1, 1);
        let b = Span::new(p.clone(), 1, 2, 1);
        assert_ne!(a, b);
    }

    #[test]
    fn test_span_neq_different_len() {
        let p = PathBuf::from("a.gd");
        let a = Span::new(p.clone(), 1, 1, 3);
        let b = Span::new(p.clone(), 1, 1, 5);
        assert_ne!(a, b);
    }

    #[test]
    fn test_span_neq_different_file() {
        let a = Span::new(PathBuf::from("a.gd"), 1, 1, 1);
        let b = Span::new(PathBuf::from("b.gd"), 1, 1, 1);
        assert_ne!(a, b);
    }

    #[test]
    fn test_span_clone_is_equal() {
        let s = Span::new(PathBuf::from("c.gd"), 5, 3, 10);
        assert_eq!(s.clone(), s);
    }

    // ── Span::merge ──────────────────────────────────────────────────────────

    #[test]
    fn test_span_merge_preserves_file() {
        let p = PathBuf::from("merge.gd");
        let a = Span::new(p.clone(), 1, 1, 3);
        let b = Span::new(p.clone(), 1, 5, 2);
        let m = Span::merge(a, b);
        assert_eq!(m.file, p);
    }

    #[test]
    fn test_span_merge_starts_at_a() {
        let p = PathBuf::from("m.gd");
        let a = Span::new(p.clone(), 2, 4, 3);
        let b = Span::new(p.clone(), 2, 9, 2);
        let m = Span::merge(a, b);
        assert_eq!(m.line, 2);
        assert_eq!(m.col, 4);
    }

    #[test]
    fn test_span_merge_same_line_length_covers_both() {
        // a covers cols 1–3, b covers cols 5–6
        // merged should cover 1–6, i.e. len = b.col + b.len - a.col = 5+2-1 = 6
        let p = PathBuf::from("m.gd");
        let a = Span::new(p.clone(), 1, 1, 3);
        let b = Span::new(p.clone(), 1, 5, 2);
        let m = Span::merge(a, b);
        assert_eq!(m.len, 6);
    }

    #[test]
    fn test_span_merge_adjacent_tokens() {
        // a covers cols 3–5 (len=3), b covers cols 6–8 (len=3)
        // merged: col=3, len = 6+3-3 = 6
        let p = PathBuf::from("m.gd");
        let a = Span::new(p.clone(), 1, 3, 3);
        let b = Span::new(p.clone(), 1, 6, 3);
        let m = Span::merge(a, b);
        assert_eq!(m.col, 3);
        assert_eq!(m.len, 6);
    }

    #[test]
    fn test_span_merge_identical_spans() {
        // merging a span with itself should return the same span
        let p = PathBuf::from("m.gd");
        let a = Span::new(p.clone(), 1, 2, 5);
        let b = Span::new(p.clone(), 1, 2, 5);
        let m = Span::merge(a, b);
        assert_eq!(m.line, 1);
        assert_eq!(m.col, 2);
        assert_eq!(m.len, 5);
    }

    #[test]
    fn test_span_merge_cross_line_starts_at_a() {
        // merging spans across lines: the result starts at a's position
        let p = PathBuf::from("m.gd");
        let a = Span::new(p.clone(), 1, 1, 4);
        let b = Span::new(p.clone(), 3, 7, 2);
        let m = Span::merge(a, b);
        assert_eq!(m.line, 1);
        assert_eq!(m.col, 1);
    }

    #[test]
    #[should_panic]
    fn test_span_merge_different_files_panics() {
        let a = Span::new(PathBuf::from("a.gd"), 1, 1, 1);
        let b = Span::new(PathBuf::from("b.gd"), 1, 1, 1);
        let _ = Span::merge(a, b);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Spanned<T>
// ─────────────────────────────────────────────────────────────────────────────

mod spanned_tests {
    use super::*;

    #[test]
    fn test_spanned_new_stores_value_and_span() {
        let sp = span(4, 2);
        let s = Spanned::new(42u32, sp.clone());
        assert_eq!(s.value, 42u32);
        assert_eq!(s.span, sp);
    }

    #[test]
    fn test_spanned_dummy_stores_value() {
        let s = Spanned::dummy("hello");
        assert_eq!(s.value, "hello");
    }

    #[test]
    fn test_spanned_dummy_debuggable() {
        let s = Spanned::dummy(99i32);
        let _ = format!("{s:?}");
    }

    #[test]
    fn test_spanned_map_transforms_value() {
        let sp = span(1, 1);
        let s = Spanned::new(10i32, sp.clone());
        let mapped = s.map(|v| v * 3);
        assert_eq!(mapped.value, 30i32);
    }

    #[test]
    fn test_spanned_map_preserves_span() {
        let sp = span(7, 4);
        let s = Spanned::new(10i32, sp.clone());
        let mapped = s.map(|v| v.to_string());
        assert_eq!(mapped.span, sp);
    }

    #[test]
    fn test_spanned_map_can_change_type() {
        let s = Spanned::dummy(42u32);
        let mapped: Spanned<String> = s.map(|v| format!("val={v}"));
        assert_eq!(mapped.value, "val=42");
    }

    #[test]
    fn test_spanned_eq_same_value_and_span() {
        let sp = span(1, 1);
        let a = Spanned::new(99u8, sp.clone());
        let b = Spanned::new(99u8, sp.clone());
        assert_eq!(a, b);
    }

    #[test]
    fn test_spanned_neq_different_value() {
        let sp = span(1, 1);
        let a = Spanned::new(1u8, sp.clone());
        let b = Spanned::new(2u8, sp.clone());
        assert_ne!(a, b);
    }

    #[test]
    fn test_spanned_neq_different_span() {
        let a = Spanned::new(5u8, span(1, 1));
        let b = Spanned::new(5u8, span(1, 2));
        assert_ne!(a, b);
    }

    #[test]
    fn test_spanned_clone_is_equal() {
        let s = Spanned::new(vec![1u8, 2, 3], span(3, 3));
        assert_eq!(s.clone(), s);
    }

    #[test]
    fn test_spanned_with_bool_value() {
        let s = Spanned::new(true, span(2, 5));
        assert!(s.value);
        let mapped = s.map(|b| !b);
        assert!(!mapped.value);
    }

    #[test]
    fn test_spanned_with_string_value() {
        let s = Spanned::new(String::from("func"), span(1, 1));
        assert_eq!(s.value, "func");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// DiagnosticLevel
// ─────────────────────────────────────────────────────────────────────────────

mod diagnostic_level_tests {
    use super::*;

    #[test]
    fn test_diagnostic_level_variants_distinct() {
        assert_ne!(DiagnosticLevel::Error, DiagnosticLevel::Warning);
        assert_ne!(DiagnosticLevel::Error, DiagnosticLevel::Note);
        assert_ne!(DiagnosticLevel::Warning, DiagnosticLevel::Note);
    }

    #[test]
    fn test_diagnostic_level_clone_eq() {
        assert_eq!(DiagnosticLevel::Error.clone(), DiagnosticLevel::Error);
        assert_eq!(DiagnosticLevel::Warning.clone(), DiagnosticLevel::Warning);
        assert_eq!(DiagnosticLevel::Note.clone(), DiagnosticLevel::Note);
    }

    #[test]
    fn test_diagnostic_level_debug() {
        let _ = format!("{:?}", DiagnosticLevel::Error);
        let _ = format!("{:?}", DiagnosticLevel::Warning);
        let _ = format!("{:?}", DiagnosticLevel::Note);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Diagnostic
// ─────────────────────────────────────────────────────────────────────────────

mod diagnostic_tests {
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
}

// ─────────────────────────────────────────────────────────────────────────────
// DiagnosticBag
// ─────────────────────────────────────────────────────────────────────────────

mod diagnostic_bag_tests {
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
}

// ─────────────────────────────────────────────────────────────────────────────
// InferredType
// ─────────────────────────────────────────────────────────────────────────────

mod inferred_type_tests {
    use super::*;

    // ── is_object ────────────────────────────────────────────────────────────

    #[test]
    fn test_inferred_type_class_is_object() {
        assert!(InferredType::Class("Node".into()).is_object());
    }

    #[test]
    fn test_inferred_type_class_empty_name_is_object() {
        assert!(InferredType::Class(String::new()).is_object());
    }

    #[test]
    fn test_inferred_type_optional_class_is_object() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Sprite2D".into())));
        assert!(ty.is_object());
    }

    #[test]
    fn test_inferred_type_optional_non_class_is_not_object() {
        assert!(!InferredType::Optional(Box::new(InferredType::Int)).is_object());
        assert!(!InferredType::Optional(Box::new(InferredType::Float)).is_object());
        assert!(!InferredType::Optional(Box::new(InferredType::GdString)).is_object());
    }

    #[test]
    fn test_inferred_type_primitives_are_not_objects() {
        let non_objects = [
            InferredType::Int,
            InferredType::Float,
            InferredType::Bool,
            InferredType::GdString,
            InferredType::StringName,
            InferredType::NodePath,
            InferredType::Vector2,
            InferredType::Vector2i,
            InferredType::Vector3,
            InferredType::Vector3i,
            InferredType::Vector4,
            InferredType::Color,
            InferredType::Rect2,
            InferredType::Rect2i,
            InferredType::Transform2D,
            InferredType::Transform3D,
            InferredType::Basis,
            InferredType::Quaternion,
            InferredType::Plane,
            InferredType::Aabb,
            InferredType::Void,
            InferredType::Variant,
        ];
        for ty in non_objects {
            assert!(!ty.is_object(), "{ty:?} should not be an object");
        }
    }

    #[test]
    fn test_inferred_type_collections_are_not_objects() {
        assert!(!InferredType::TypedArray(Box::new(InferredType::Int)).is_object());
        assert!(!InferredType::UntypedArray.is_object());
        assert!(!InferredType::Dictionary.is_object());
        assert!(!InferredType::PackedByteArray.is_object());
        assert!(!InferredType::PackedInt32Array.is_object());
        assert!(!InferredType::PackedInt64Array.is_object());
        assert!(!InferredType::PackedFloat32Array.is_object());
        assert!(!InferredType::PackedFloat64Array.is_object());
        assert!(!InferredType::PackedStringArray.is_object());
        assert!(!InferredType::PackedVector2Array.is_object());
        assert!(!InferredType::PackedVector3Array.is_object());
        assert!(!InferredType::PackedColorArray.is_object());
    }

    #[test]
    fn test_inferred_type_callable_signal_are_not_objects() {
        assert!(!InferredType::Callable.is_object());
        assert!(!InferredType::Signal.is_object());
    }

    // ── is_primitive ─────────────────────────────────────────────────────────

    #[test]
    fn test_inferred_type_int_is_primitive() {
        assert!(InferredType::Int.is_primitive());
    }

    #[test]
    fn test_inferred_type_float_is_primitive() {
        assert!(InferredType::Float.is_primitive());
    }

    #[test]
    fn test_inferred_type_bool_is_primitive() {
        assert!(InferredType::Bool.is_primitive());
    }

    #[test]
    fn test_inferred_type_gdstring_is_primitive() {
        assert!(InferredType::GdString.is_primitive());
    }

    #[test]
    fn test_inferred_type_stringname_is_primitive() {
        assert!(InferredType::StringName.is_primitive());
    }

    #[test]
    fn test_inferred_type_nodepath_is_primitive() {
        assert!(InferredType::NodePath.is_primitive());
    }

    #[test]
    fn test_inferred_type_math_types_are_primitive() {
        let math_primitives = [
            InferredType::Vector2,
            InferredType::Vector2i,
            InferredType::Vector3,
            InferredType::Vector3i,
            InferredType::Vector4,
            InferredType::Color,
            InferredType::Rect2,
            InferredType::Rect2i,
            InferredType::Transform2D,
            InferredType::Transform3D,
            InferredType::Basis,
            InferredType::Quaternion,
            InferredType::Plane,
            InferredType::Aabb,
        ];
        for ty in math_primitives {
            assert!(ty.is_primitive(), "{ty:?} should be primitive");
        }
    }

    #[test]
    fn test_inferred_type_class_is_not_primitive() {
        assert!(!InferredType::Class("Foo".into()).is_primitive());
    }

    #[test]
    fn test_inferred_type_optional_is_not_primitive() {
        assert!(!InferredType::Optional(Box::new(InferredType::Int)).is_primitive());
        assert!(!InferredType::Optional(Box::new(InferredType::Class("X".into()))).is_primitive());
    }

    #[test]
    fn test_inferred_type_collections_are_not_primitive() {
        assert!(!InferredType::TypedArray(Box::new(InferredType::Int)).is_primitive());
        assert!(!InferredType::UntypedArray.is_primitive());
        assert!(!InferredType::Dictionary.is_primitive());
        assert!(!InferredType::PackedByteArray.is_primitive());
        assert!(!InferredType::PackedInt32Array.is_primitive());
        assert!(!InferredType::PackedInt64Array.is_primitive());
        assert!(!InferredType::PackedFloat32Array.is_primitive());
        assert!(!InferredType::PackedFloat64Array.is_primitive());
        assert!(!InferredType::PackedStringArray.is_primitive());
        assert!(!InferredType::PackedVector2Array.is_primitive());
        assert!(!InferredType::PackedVector3Array.is_primitive());
        assert!(!InferredType::PackedColorArray.is_primitive());
    }

    #[test]
    fn test_inferred_type_void_is_not_primitive() {
        assert!(!InferredType::Void.is_primitive());
    }

    #[test]
    fn test_inferred_type_variant_is_not_primitive() {
        assert!(!InferredType::Variant.is_primitive());
    }

    #[test]
    fn test_inferred_type_callable_is_not_primitive() {
        assert!(!InferredType::Callable.is_primitive());
    }

    #[test]
    fn test_inferred_type_signal_is_not_primitive() {
        assert!(!InferredType::Signal.is_primitive());
    }

    // ── unwrap_optional ───────────────────────────────────────────────────────

    #[test]
    fn test_inferred_type_unwrap_optional_with_class() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
        let inner = ty.unwrap_optional().unwrap();
        assert_eq!(*inner, InferredType::Class("Node".into()));
    }

    #[test]
    fn test_inferred_type_unwrap_optional_with_int() {
        let ty = InferredType::Optional(Box::new(InferredType::Int));
        let inner = ty.unwrap_optional().unwrap();
        assert_eq!(*inner, InferredType::Int);
    }

    #[test]
    fn test_inferred_type_unwrap_optional_with_gdstring() {
        let ty = InferredType::Optional(Box::new(InferredType::GdString));
        assert_eq!(*ty.unwrap_optional().unwrap(), InferredType::GdString);
    }

    #[test]
    fn test_inferred_type_unwrap_optional_nested() {
        // Optional(Optional(Int)) — inner is Optional(Int)
        let inner_opt = InferredType::Optional(Box::new(InferredType::Int));
        let ty = InferredType::Optional(Box::new(inner_opt.clone()));
        assert_eq!(*ty.unwrap_optional().unwrap(), inner_opt);
    }

    #[test]
    fn test_inferred_type_unwrap_optional_on_int_returns_none() {
        assert!(InferredType::Int.unwrap_optional().is_none());
    }

    #[test]
    fn test_inferred_type_unwrap_optional_on_class_returns_none() {
        assert!(InferredType::Class("Foo".into()).unwrap_optional().is_none());
    }

    #[test]
    fn test_inferred_type_unwrap_optional_on_void_returns_none() {
        assert!(InferredType::Void.unwrap_optional().is_none());
    }

    #[test]
    fn test_inferred_type_unwrap_optional_on_variant_returns_none() {
        assert!(InferredType::Variant.unwrap_optional().is_none());
    }

    #[test]
    fn test_inferred_type_unwrap_optional_on_vector2_returns_none() {
        assert!(InferredType::Vector2.unwrap_optional().is_none());
    }

    // ── class_name ────────────────────────────────────────────────────────────

    #[test]
    fn test_inferred_type_class_name_on_class() {
        let ty = InferredType::Class("Sprite2D".into());
        assert_eq!(ty.class_name(), Some("Sprite2D"));
    }

    #[test]
    fn test_inferred_type_class_name_on_class_node() {
        assert_eq!(InferredType::Class("Node".into()).class_name(), Some("Node"));
    }

    #[test]
    fn test_inferred_type_class_name_on_optional_class() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Node3D".into())));
        assert_eq!(ty.class_name(), Some("Node3D"));
    }

    #[test]
    fn test_inferred_type_class_name_on_optional_non_class_returns_none() {
        assert!(InferredType::Optional(Box::new(InferredType::Int)).class_name().is_none());
        assert!(InferredType::Optional(Box::new(InferredType::Float)).class_name().is_none());
        assert!(InferredType::Optional(Box::new(InferredType::Vector3)).class_name().is_none());
    }

    #[test]
    fn test_inferred_type_class_name_on_primitives_returns_none() {
        let non_classes = [
            InferredType::Int,
            InferredType::Float,
            InferredType::Bool,
            InferredType::GdString,
            InferredType::Vector2,
            InferredType::Void,
            InferredType::Variant,
        ];
        for ty in non_classes {
            assert!(ty.class_name().is_none(), "{ty:?} should have no class_name");
        }
    }

    #[test]
    fn test_inferred_type_class_name_on_collections_returns_none() {
        assert!(InferredType::TypedArray(Box::new(InferredType::Int)).class_name().is_none());
        assert!(InferredType::UntypedArray.class_name().is_none());
        assert!(InferredType::Dictionary.class_name().is_none());
    }

    // ── Clone / PartialEq / Eq ────────────────────────────────────────────────

    #[test]
    fn test_inferred_type_eq_primitives() {
        assert_eq!(InferredType::Int, InferredType::Int);
        assert_eq!(InferredType::Float, InferredType::Float);
        assert_ne!(InferredType::Int, InferredType::Float);
    }

    #[test]
    fn test_inferred_type_eq_class_by_name() {
        assert_eq!(
            InferredType::Class("Foo".into()),
            InferredType::Class("Foo".into()),
        );
        assert_ne!(
            InferredType::Class("Foo".into()),
            InferredType::Class("Bar".into()),
        );
    }

    #[test]
    fn test_inferred_type_eq_typed_array() {
        let a = InferredType::TypedArray(Box::new(InferredType::Int));
        let b = InferredType::TypedArray(Box::new(InferredType::Int));
        let c = InferredType::TypedArray(Box::new(InferredType::Float));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn test_inferred_type_eq_optional() {
        let a = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
        let b = InferredType::Optional(Box::new(InferredType::Class("Node".into())));
        let c = InferredType::Optional(Box::new(InferredType::Class("Sprite2D".into())));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn test_inferred_type_clone_preserves_value() {
        let ty = InferredType::Optional(Box::new(InferredType::Class("Foo".into())));
        assert_eq!(ty.clone(), ty);
    }

    #[test]
    fn test_inferred_type_debug_all_variants() {
        let variants: Vec<InferredType> = vec![
            InferredType::Int,
            InferredType::Float,
            InferredType::Bool,
            InferredType::GdString,
            InferredType::StringName,
            InferredType::NodePath,
            InferredType::Vector2,
            InferredType::Vector2i,
            InferredType::Vector3,
            InferredType::Vector3i,
            InferredType::Vector4,
            InferredType::Color,
            InferredType::Rect2,
            InferredType::Rect2i,
            InferredType::Transform2D,
            InferredType::Transform3D,
            InferredType::Basis,
            InferredType::Quaternion,
            InferredType::Plane,
            InferredType::Aabb,
            InferredType::TypedArray(Box::new(InferredType::Int)),
            InferredType::UntypedArray,
            InferredType::Dictionary,
            InferredType::PackedByteArray,
            InferredType::PackedInt32Array,
            InferredType::PackedInt64Array,
            InferredType::PackedFloat32Array,
            InferredType::PackedFloat64Array,
            InferredType::PackedStringArray,
            InferredType::PackedVector2Array,
            InferredType::PackedVector3Array,
            InferredType::PackedColorArray,
            InferredType::Callable,
            InferredType::Signal,
            InferredType::Variant,
            InferredType::Class("Node".into()),
            InferredType::Optional(Box::new(InferredType::Class("Node".into()))),
            InferredType::Void,
        ];
        for ty in &variants {
            let _ = format!("{ty:?}"); // must not panic
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeEnv
// ─────────────────────────────────────────────────────────────────────────────

mod type_env_tests {
    use super::*;

    fn env_with_local(name: &str, ty: InferredType) -> TypeEnv {
        let mut b = TypeEnvBuilder::new();
        b.insert_local(name.to_string(), ty);
        b.build()
    }

    // ── lookup miss ──────────────────────────────────────────────────────────

    #[test]
    fn test_type_env_lookup_miss_on_empty_env() {
        let env = TypeEnvBuilder::new().build();
        assert!(env.lookup("nonexistent").is_none());
    }

    #[test]
    fn test_type_env_lookup_miss_name_not_present() {
        let env = env_with_local("x", InferredType::Int);
        assert!(env.lookup("y").is_none());
    }

    // ── lookup hit ───────────────────────────────────────────────────────────

    #[test]
    fn test_type_env_lookup_hit_returns_correct_type() {
        let env = env_with_local("hp", InferredType::Int);
        assert_eq!(env.lookup("hp"), Some(&InferredType::Int));
    }

    #[test]
    fn test_type_env_lookup_hit_class_type() {
        let env = env_with_local("node", InferredType::Class("Node2D".into()));
        assert_eq!(env.lookup("node"), Some(&InferredType::Class("Node2D".into())));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TypeEnvBuilder
// ─────────────────────────────────────────────────────────────────────────────

mod type_env_builder_tests {
    use super::*;

    // ── scope: variable removed after pop ────────────────────────────────────

    #[test]
    fn test_builder_variable_not_visible_after_pop_scope() {
        let mut b = TypeEnvBuilder::new();
        b.push_scope();
        b.insert_local("temp".to_string(), InferredType::Float);
        b.pop_scope();
        let env = b.build();
        assert!(env.lookup("temp").is_none(), "temp was in a popped scope and must not be visible");
    }

    // ── scope: inner shadows outer ───────────────────────────────────────────

    #[test]
    fn test_builder_inner_scope_shadows_outer() {
        let mut b = TypeEnvBuilder::new();
        b.insert_local("x".to_string(), InferredType::Int);
        b.push_scope();
        b.insert_local("x".to_string(), InferredType::Float);
        let env = b.build();
        // The inner binding (Float) must shadow the outer one (Int).
        assert_eq!(env.lookup("x"), Some(&InferredType::Float));
    }

    // ── scope: outer still visible from inner ────────────────────────────────

    #[test]
    fn test_builder_outer_variable_visible_in_inner_scope() {
        let mut b = TypeEnvBuilder::new();
        b.insert_local("outer_var".to_string(), InferredType::Bool);
        b.push_scope();
        let env = b.build();
        assert_eq!(env.lookup("outer_var"), Some(&InferredType::Bool));
    }

    // ── pop on empty stack panics ────────────────────────────────────────────

    #[test]
    #[should_panic]
    fn test_builder_pop_scope_on_empty_stack_panics() {
        let mut b = TypeEnvBuilder::new();
        b.pop_scope(); // no matching push — must panic
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Test helpers (test_utils)
// ─────────────────────────────────────────────────────────────────────────────

mod test_utils_tests {
    use super::*;
    use super::super::test_utils::*;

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
}
