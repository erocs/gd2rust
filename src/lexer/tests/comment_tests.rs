use super::*;

#[test]
fn test_lex_inline_comment_stripped() {
    // Comment text should not appear as Ident tokens
    let toks = tokens("var x = 5 # this is x\n");
    let has_comment_ident = toks.iter().any(|t| {
        matches!(t, Token::Ident(s) if s == "this" || s == "is")
    });
    assert!(!has_comment_ident, "comment words must not become Ident tokens; tokens: {toks:?}");
}

#[test]
fn test_lex_inline_comment_does_not_affect_preceding_tokens() {
    let toks = tokens("var x = 5 # comment\n");
    assert!(toks.contains(&Token::Var), "expected Var; tokens: {toks:?}");
    assert!(toks.contains(&Token::Ident("x".into())), "expected Ident(x); tokens: {toks:?}");
    assert!(toks.contains(&Token::Eq), "expected Eq; tokens: {toks:?}");
    assert!(toks.contains(&Token::IntLit(5)), "expected IntLit(5); tokens: {toks:?}");
}

#[test]
fn test_lex_whole_line_comment_does_not_produce_ident_tokens() {
    let toks = tokens("# this entire line is a comment\n");
    let has_ident = toks.iter().any(|t| matches!(t, Token::Ident(_)));
    assert!(!has_ident, "whole-line comment should not produce Ident tokens; tokens: {toks:?}");
}

#[test]
fn test_lex_comment_does_not_produce_keyword_tokens() {
    // Keywords inside a comment must not be tokenised
    let toks = tokens("# func var if\n");
    assert!(!toks.contains(&Token::Func), "Func must not appear inside comment; tokens: {toks:?}");
    assert!(!toks.contains(&Token::Var), "Var must not appear inside comment; tokens: {toks:?}");
    assert!(!toks.contains(&Token::If), "If must not appear inside comment; tokens: {toks:?}");
}

#[test]
fn test_lex_comment_between_statements_does_not_disrupt_flow() {
    let toks = tokens("var x = 1\n# comment\nvar y = 2\n");
    assert!(toks.contains(&Token::Var), "expected Var; tokens: {toks:?}");
    assert!(toks.contains(&Token::Ident("x".into())), "expected Ident(x); tokens: {toks:?}");
    assert!(toks.contains(&Token::Ident("y".into())), "expected Ident(y); tokens: {toks:?}");
}

#[test]
fn test_lex_hash_in_string_is_not_comment() {
    let (spanned, errors) = lex(r#""hello # world""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(spanned[0].value, Token::StringLit("hello # world".into()));
}
