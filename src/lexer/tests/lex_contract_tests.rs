use super::*;

#[test]
fn test_lex_empty_string_returns_only_eof() {
    assert_eq!(tokens(""), vec![Token::Eof]);
}

#[test]
fn test_lex_spaces_only_returns_only_eof() {
    assert_eq!(tokens("   "), vec![Token::Eof]);
}

#[test]
fn test_lex_stream_is_never_empty() {
    let (spanned, _) = lex("", test_file());
    assert!(!spanned.is_empty());
}

#[test]
fn test_lex_stream_always_ends_with_eof_empty() {
    let (spanned, _) = lex("", test_file());
    assert_eq!(spanned.last().unwrap().value, Token::Eof);
}

#[test]
fn test_lex_stream_always_ends_with_eof_single_keyword() {
    let (spanned, _) = lex("func", test_file());
    assert_eq!(spanned.last().unwrap().value, Token::Eof);
}

#[test]
fn test_lex_stream_always_ends_with_eof_multiline() {
    let (spanned, _) = lex("if true:\n    pass\n", test_file());
    assert_eq!(spanned.last().unwrap().value, Token::Eof);
}

#[test]
fn test_lex_stream_always_ends_with_eof_on_error() {
    let (spanned, errors) = lex("var x = `", test_file());
    assert!(!errors.is_empty());
    assert_eq!(spanned.last().unwrap().value, Token::Eof);
}

#[test]
fn test_lex_valid_source_empty_errors_var() {
    let (_, errors) = lex("var x = 5\n", test_file());
    assert!(errors.is_empty());
}

#[test]
fn test_lex_valid_source_empty_errors_func() {
    let (_, errors) = lex("func foo():\n    pass\n", test_file());
    assert!(errors.is_empty());
}

#[test]
fn test_lex_span_file_matches_argument_for_all_tokens() {
    let file = PathBuf::from("src/my_script.gd");
    let (spanned, _) = lex("func foo():\n    pass\n", file.clone());
    for tok in &spanned {
        assert_eq!(tok.span.file, file, "token {:?} has wrong span.file", tok.value);
    }
}

#[test]
fn test_lex_span_file_matches_res_path() {
    let file = PathBuf::from("res://levels/world.gd");
    let (spanned, _) = lex("var x = 1\n", file.clone());
    for tok in &spanned {
        assert_eq!(tok.span.file, file);
    }
}

#[test]
fn test_lex_single_keyword_produces_keyword_and_eof() {
    // From the spec example
    assert_eq!(tokens("func"), vec![Token::Func, Token::Eof]);
}
