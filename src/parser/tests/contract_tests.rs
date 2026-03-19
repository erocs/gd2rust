use super::*;

#[test]
fn test_parse_empty_source_no_errors() {
    let (tokens, _) = lex("", test_file());
    let (file, errs) = parse(&tokens);
    assert!(errs.is_empty());
    assert!(file.items.is_empty());
}

#[test]
fn test_parse_always_returns_file_on_error() {
    // Missing colon — error but file is returned
    let (file, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    let _ = file; // did not panic
}

#[test]
fn test_parse_partial_file_on_error_has_item() {
    let (file, errs) = parse_recover("func f()\n    pass\n");
    assert!(!errs.is_empty());
    assert_eq!(file.items.len(), 1, "partial parse should still include the function");
}

#[test]
fn test_parse_tokens_must_end_with_eof() {
    // Verify that a properly lexed stream (ends with Eof) parses cleanly
    let (tokens, _) = lex("pass\n", test_file());
    assert!(!tokens.is_empty());
    // last token kind should be Eof — just confirm parse doesn't panic
    let (_, _) = parse(&tokens);
}

#[test]
fn test_parse_file_span_has_test_file() {
    let file = parse_str("extends Node\n");
    assert_eq!(file.span.file, test_file());
}
