use super::*;

// ── Triple-quoted multiline strings: """...""" ────────────────────────────────

#[test]
fn test_triple_string_lexes_without_error() {
    let (_, errors) = lex(r#""""hello""""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors for triple-string: {errors:?}");
}

#[test]
fn test_triple_string_produces_string_lit_token() {
    let toks = tokens(r#""""hello""""#);
    assert!(
        toks.iter().any(|t| matches!(t, Token::StringLit(_))),
        "expected StringLit token; got: {toks:?}"
    );
}

#[test]
fn test_triple_string_value_matches_content() {
    let toks = tokens(r#""""hello""""#);
    let val = toks.iter().find_map(|t| if let Token::StringLit(s) = t { Some(s.clone()) } else { None });
    assert_eq!(val, Some("hello".to_string()));
}

#[test]
fn test_triple_string_with_embedded_newline_lexes_without_error() {
    let src = "\"\"\"line one\nline two\"\"\"";
    let (_, errors) = lex(src, test_file());
    assert!(errors.is_empty(), "expected no errors for multiline triple string: {errors:?}");
}

#[test]
fn test_triple_string_value_contains_newline() {
    let src = "\"\"\"line one\nline two\"\"\"";
    let (tokens, _) = lex(src, test_file());
    let val = tokens.iter().find_map(|t| {
        if let Token::StringLit(s) = &t.value { Some(s.clone()) } else { None }
    });
    let val = val.expect("expected StringLit token");
    assert!(val.contains('\n'), "expected newline in triple-string value, got: {val:?}");
}

#[test]
fn test_empty_triple_string() {
    let toks = tokens(r#""""""""#);
    let val = toks.iter().find_map(|t| if let Token::StringLit(s) = t { Some(s.clone()) } else { None });
    assert_eq!(val, Some(String::new()));
}

#[test]
fn test_triple_string_containing_single_quotes() {
    let src = r#""""she said 'hi'""""#;
    let (_, errors) = lex(src, test_file());
    assert!(errors.is_empty(), "expected no errors: {errors:?}");
    let toks = tokens(src);
    let val = toks.iter().find_map(|t| if let Token::StringLit(s) = t { Some(s.clone()) } else { None });
    assert!(val.unwrap().contains('\''), "expected single quote in triple-string value");
}
