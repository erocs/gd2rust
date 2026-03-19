use super::*;

#[test]
fn test_lex_keyword_and() {
    assert_eq!(tokens("and"), vec![Token::And, Token::Eof]);
}

#[test]
fn test_lex_keyword_as() {
    assert_eq!(tokens("as"), vec![Token::As, Token::Eof]);
}

#[test]
fn test_lex_keyword_assert() {
    assert_eq!(tokens("assert"), vec![Token::Assert, Token::Eof]);
}

#[test]
fn test_lex_keyword_await() {
    assert_eq!(tokens("await"), vec![Token::Await, Token::Eof]);
}

#[test]
fn test_lex_keyword_break() {
    assert_eq!(tokens("break"), vec![Token::Break, Token::Eof]);
}

#[test]
fn test_lex_keyword_class_name() {
    assert_eq!(tokens("class_name"), vec![Token::ClassName, Token::Eof]);
}

#[test]
fn test_lex_keyword_class() {
    assert_eq!(tokens("class"), vec![Token::Class, Token::Eof]);
}

#[test]
fn test_lex_keyword_const() {
    assert_eq!(tokens("const"), vec![Token::Const, Token::Eof]);
}

#[test]
fn test_lex_keyword_continue() {
    assert_eq!(tokens("continue"), vec![Token::Continue, Token::Eof]);
}

#[test]
fn test_lex_keyword_elif() {
    assert_eq!(tokens("elif"), vec![Token::Elif, Token::Eof]);
}

#[test]
fn test_lex_keyword_else() {
    assert_eq!(tokens("else"), vec![Token::Else, Token::Eof]);
}

#[test]
fn test_lex_keyword_enum() {
    assert_eq!(tokens("enum"), vec![Token::Enum, Token::Eof]);
}

#[test]
fn test_lex_keyword_extends() {
    assert_eq!(tokens("extends"), vec![Token::Extends, Token::Eof]);
}

#[test]
fn test_lex_keyword_for() {
    assert_eq!(tokens("for"), vec![Token::For, Token::Eof]);
}

#[test]
fn test_lex_keyword_func() {
    assert_eq!(tokens("func"), vec![Token::Func, Token::Eof]);
}

#[test]
fn test_lex_keyword_if() {
    assert_eq!(tokens("if"), vec![Token::If, Token::Eof]);
}

#[test]
fn test_lex_keyword_in() {
    assert_eq!(tokens("in"), vec![Token::In, Token::Eof]);
}

#[test]
fn test_lex_keyword_is() {
    assert_eq!(tokens("is"), vec![Token::Is, Token::Eof]);
}

#[test]
fn test_lex_keyword_match() {
    assert_eq!(tokens("match"), vec![Token::Match, Token::Eof]);
}

#[test]
fn test_lex_keyword_not() {
    assert_eq!(tokens("not"), vec![Token::Not, Token::Eof]);
}

#[test]
fn test_lex_keyword_or() {
    assert_eq!(tokens("or"), vec![Token::Or, Token::Eof]);
}

#[test]
fn test_lex_keyword_pass() {
    assert_eq!(tokens("pass"), vec![Token::Pass, Token::Eof]);
}

#[test]
fn test_lex_keyword_return() {
    assert_eq!(tokens("return"), vec![Token::Return, Token::Eof]);
}

#[test]
fn test_lex_keyword_self() {
    assert_eq!(tokens("self"), vec![Token::SelfKw, Token::Eof]);
}

#[test]
fn test_lex_keyword_signal() {
    assert_eq!(tokens("signal"), vec![Token::Signal, Token::Eof]);
}

#[test]
fn test_lex_keyword_static() {
    assert_eq!(tokens("static"), vec![Token::Static, Token::Eof]);
}

#[test]
fn test_lex_keyword_super() {
    assert_eq!(tokens("super"), vec![Token::Super, Token::Eof]);
}

#[test]
fn test_lex_keyword_var() {
    assert_eq!(tokens("var"), vec![Token::Var, Token::Eof]);
}

#[test]
fn test_lex_keyword_void() {
    assert_eq!(tokens("void"), vec![Token::Void, Token::Eof]);
}

#[test]
fn test_lex_keyword_while() {
    assert_eq!(tokens("while"), vec![Token::While, Token::Eof]);
}

// ── Case sensitivity ──────────────────────────────────────────────────────

#[test]
fn test_lex_keywords_are_case_sensitive_func() {
    // "Func" is an identifier, not the func keyword
    assert_eq!(tokens("Func"), vec![Token::Ident("Func".into()), Token::Eof]);
}

#[test]
fn test_lex_keywords_are_case_sensitive_var() {
    assert_eq!(tokens("Var"), vec![Token::Ident("Var".into()), Token::Eof]);
}

#[test]
fn test_lex_keywords_all_caps_is_ident() {
    assert_eq!(tokens("FUNC"), vec![Token::Ident("FUNC".into()), Token::Eof]);
}

// ── Keyword prefix is identifier ──────────────────────────────────────────

#[test]
fn test_lex_keyword_prefix_is_ident_function() {
    // "function" is not the "func" keyword
    assert_eq!(tokens("function"), vec![Token::Ident("function".into()), Token::Eof]);
}

#[test]
fn test_lex_keyword_prefix_is_ident_variable() {
    assert_eq!(tokens("variable"), vec![Token::Ident("variable".into()), Token::Eof]);
}

// ── class vs class_name disambiguation ───────────────────────────────────

#[test]
fn test_lex_class_not_confused_with_class_name() {
    let toks = tokens("class Foo");
    assert_eq!(toks[0], Token::Class);
    assert_ne!(toks[0], Token::ClassName);
}

#[test]
fn test_lex_class_name_in_context() {
    let toks = tokens("class_name PlayerController");
    assert_eq!(toks[0], Token::ClassName);
    assert_eq!(toks[1], Token::Ident("PlayerController".into()));
}
