use super::*;

// ── StringName literal syntax: &"name" ────────────────────────────────────────

#[test]
fn test_amp_before_string_lexes_without_error() {
    // &"name" must lex cleanly — the lexer produces Amp + StringLit, no error
    let (_, errors) = lex(r#"&"my_signal""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors for &\"name\": {errors:?}");
}

#[test]
fn test_amp_string_produces_amp_then_string_lit() {
    let toks = tokens(r#"&"connect""#);
    assert_eq!(toks, vec![
        Token::Amp,
        Token::StringLit("connect".to_string()),
        Token::Eof,
    ]);
}
