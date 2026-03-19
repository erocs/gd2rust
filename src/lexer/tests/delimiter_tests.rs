use super::*;

#[test]
fn test_lex_lparen() {
    assert_eq!(tokens("("), vec![Token::LParen, Token::Eof]);
}

#[test]
fn test_lex_rparen() {
    assert_eq!(tokens(")"), vec![Token::RParen, Token::Eof]);
}

#[test]
fn test_lex_lbracket() {
    assert_eq!(tokens("["), vec![Token::LBracket, Token::Eof]);
}

#[test]
fn test_lex_rbracket() {
    assert_eq!(tokens("]"), vec![Token::RBracket, Token::Eof]);
}

#[test]
fn test_lex_lbrace() {
    assert_eq!(tokens("{"), vec![Token::LBrace, Token::Eof]);
}

#[test]
fn test_lex_rbrace() {
    assert_eq!(tokens("}"), vec![Token::RBrace, Token::Eof]);
}

#[test]
fn test_lex_comma() {
    assert_eq!(tokens(","), vec![Token::Comma, Token::Eof]);
}

#[test]
fn test_lex_dot() {
    assert_eq!(tokens("."), vec![Token::Dot, Token::Eof]);
}

#[test]
fn test_lex_dotdot_range() {
    assert_eq!(tokens(".."), vec![Token::DotDot, Token::Eof]);
}

#[test]
fn test_lex_dotdot_not_two_dots() {
    let toks = tokens("..");
    assert_eq!(toks[0], Token::DotDot);
}

#[test]
fn test_lex_dot_vs_dotdot_are_different() {
    assert_ne!(tokens(".")[0], tokens("..")[0]);
}

#[test]
fn test_lex_colon() {
    assert_eq!(tokens(":"), vec![Token::Colon, Token::Eof]);
}

#[test]
fn test_lex_arrow_return_type() {
    assert_eq!(tokens("->"), vec![Token::Arrow, Token::Eof]);
}

#[test]
fn test_lex_arrow_not_minus_gt() {
    let toks = tokens("->");
    assert_eq!(toks[0], Token::Arrow);
    assert_ne!(toks[0], Token::Minus);
}

#[test]
fn test_lex_coloneq_inferred_assign() {
    assert_eq!(tokens(":="), vec![Token::ColonEq, Token::Eof]);
}

#[test]
fn test_lex_coloneq_not_colon_eq() {
    let toks = tokens(":=");
    assert_eq!(toks[0], Token::ColonEq);
}

#[test]
fn test_lex_dollar_get_node_prefix() {
    assert_eq!(tokens("$"), vec![Token::Dollar, Token::Eof]);
}

#[test]
fn test_lex_dollar_before_ident() {
    let toks = tokens("$Player");
    assert_eq!(toks[0], Token::Dollar);
    assert_eq!(toks[1], Token::Ident("Player".into()));
}

#[test]
fn test_lex_percent_before_ident_two_tokens() {
    // Per spec: %health_bar → [Percent, Ident("health_bar")]
    // The lexer always emits Percent; parser disambiguates modulo vs unique-node by position.
    let toks = tokens("%health_bar");
    assert_eq!(toks[0], Token::Percent);
    assert_eq!(toks[1], Token::Ident("health_bar".into()));
}

#[test]
fn test_lex_percent_infix_is_still_percent() {
    // x % 2 — Percent in infix position is the modulo operator token (same token kind)
    let toks = tokens("x % 2");
    assert!(
        toks.contains(&Token::Percent),
        "expected Percent token in \"x % 2\"; tokens: {toks:?}",
    );
}
