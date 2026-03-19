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
