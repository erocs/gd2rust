use super::*;

#[test]
fn test_lex_invalid_char_backtick_produces_error() {
    // From the spec example
    let (_, errors) = lex("var x = `", test_file());
    assert_eq!(errors.len(), 1);
}

#[test]
fn test_lex_invalid_char_backtick_error_message() {
    let (_, errors) = lex("var x = `", test_file());
    assert!(
        errors[0].message.contains("unexpected character")
            || errors[0].message.contains("unexpected"),
        "error message was: {:?}",
        errors[0].message,
    );
}

#[test]
fn test_lex_invalid_char_stream_still_contains_var() {
    // From the spec example
    let (toks, _) = lex_test("var x = `");
    assert!(toks.contains(&Token::Var), "expected Var token; tokens: {toks:?}");
}

#[test]
fn test_lex_invalid_char_stream_still_contains_ident() {
    let (toks, _) = lex_test("var x = `");
    assert!(
        toks.contains(&Token::Ident("x".into())),
        "expected Ident(x) token; tokens: {toks:?}",
    );
}

#[test]
fn test_lex_invalid_char_stream_still_contains_eq() {
    let (toks, _) = lex_test("var x = `");
    assert!(toks.contains(&Token::Eq), "expected Eq token; tokens: {toks:?}");
}

#[test]
fn test_lex_invalid_char_stream_ends_with_eof() {
    let (toks, _) = lex_test("var x = `");
    assert_eq!(*toks.last().unwrap(), Token::Eof);
}

#[test]
fn test_lex_multiple_invalid_chars_collected() {
    // Two invalid chars should produce at least 2 errors (or 1 combined) — not abort early
    let (_, errors) = lex("` `", test_file());
    assert!(!errors.is_empty(), "backtick chars should produce at least one error");
    // At minimum, the stream still contains Eof
}

#[test]
fn test_lex_multiple_invalid_chars_stream_has_eof() {
    let (toks, _) = lex_test("` `");
    assert_eq!(*toks.last().unwrap(), Token::Eof);
}

#[test]
fn test_lex_error_span_points_to_invalid_char_position() {
    // The backtick in "var x = `" is at column 9 on line 1
    let (_, errors) = lex("var x = `", test_file());
    assert!(!errors.is_empty(), "expected at least one error for backtick");
    assert_eq!(errors[0].span.line, 1);
    assert_eq!(errors[0].span.col, 9);
}

#[test]
fn test_lex_unterminated_string_produces_error() {
    let (_, errors) = lex(r#""unterminated"#, test_file());
    assert!(!errors.is_empty(), "unterminated string literal should produce an error");
}

#[test]
fn test_lex_unterminated_string_stream_has_eof() {
    let (toks, _) = lex_test(r#""unterminated"#);
    assert_eq!(*toks.last().unwrap(), Token::Eof);
}

#[test]
fn test_lex_error_after_valid_tokens_recovers() {
    // Errors beyond the first do not abort tokenisation
    let (toks, errors) = lex("func foo() ` var x\n", test_file());
    assert!(!errors.is_empty(), "backtick should produce at least one error");
    assert!(toks.iter().any(|t| *t == Token::Func), "Func token should still be emitted");
    assert!(toks.iter().any(|t| *t == Token::Var), "Var token should still be emitted");
}
