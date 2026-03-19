use super::*;

// ── Debug ─────────────────────────────────────────────────────────────────

#[test]
fn test_token_debug_literal_variants() {
    let _ = format!("{:?}", Token::IntLit(42));
    let _ = format!("{:?}", Token::FloatLit(3.14));
    let _ = format!("{:?}", Token::StringLit("hi".into()));
    let _ = format!("{:?}", Token::BoolLit(true));
    let _ = format!("{:?}", Token::Null);
}

#[test]
fn test_token_debug_ident_annotation() {
    let _ = format!("{:?}", Token::Ident("foo".into()));
    let _ = format!("{:?}", Token::Annotation("export".into()));
}

#[test]
fn test_token_debug_all_keywords() {
    let keywords = [
        Token::And, Token::As, Token::Assert, Token::Await, Token::Break,
        Token::ClassName, Token::Class, Token::Const, Token::Continue,
        Token::Elif, Token::Else, Token::Enum, Token::Extends, Token::For,
        Token::Func, Token::If, Token::In, Token::Is, Token::Match,
        Token::Not, Token::Or, Token::Pass, Token::Return, Token::SelfKw,
        Token::Signal, Token::Static, Token::Super, Token::Var,
        Token::Void, Token::While,
    ];
    for kw in &keywords {
        let _ = format!("{kw:?}");
    }
}

#[test]
fn test_token_debug_all_operators() {
    let ops = [
        Token::Plus, Token::Minus, Token::Star, Token::Slash, Token::Percent,
        Token::StarStar, Token::Amp, Token::Pipe, Token::Caret, Token::Tilde,
        Token::LtLt, Token::GtGt, Token::EqEq, Token::BangEq, Token::Lt,
        Token::Gt, Token::LtEq, Token::GtEq, Token::Eq, Token::PlusEq,
        Token::MinusEq, Token::StarEq, Token::SlashEq, Token::PercentEq,
        Token::AmpEq, Token::PipeEq, Token::CaretEq,
    ];
    for op in &ops {
        let _ = format!("{op:?}");
    }
}

#[test]
fn test_token_debug_all_delimiters() {
    let delimiters = [
        Token::LParen, Token::RParen, Token::LBracket, Token::RBracket,
        Token::LBrace, Token::RBrace, Token::Comma, Token::Dot,
        Token::DotDot, Token::Colon, Token::Arrow, Token::ColonEq,
        Token::Dollar,
    ];
    for d in &delimiters {
        let _ = format!("{d:?}");
    }
}

#[test]
fn test_token_debug_structure_variants() {
    let _ = format!("{:?}", Token::Newline);
    let _ = format!("{:?}", Token::Indent);
    let _ = format!("{:?}", Token::Dedent);
    let _ = format!("{:?}", Token::Nl);
    let _ = format!("{:?}", Token::Eof);
}

// ── PartialEq ─────────────────────────────────────────────────────────────

#[test]
fn test_token_eq_same_unit_keywords() {
    assert_eq!(Token::Func, Token::Func);
    assert_eq!(Token::Var, Token::Var);
    assert_eq!(Token::If, Token::If);
    assert_eq!(Token::Return, Token::Return);
    assert_eq!(Token::Null, Token::Null);
    assert_eq!(Token::Eof, Token::Eof);
}

#[test]
fn test_token_eq_same_unit_operators() {
    assert_eq!(Token::Plus, Token::Plus);
    assert_eq!(Token::StarStar, Token::StarStar);
    assert_eq!(Token::EqEq, Token::EqEq);
    assert_eq!(Token::Arrow, Token::Arrow);
}

#[test]
fn test_token_eq_intlit_same_value() {
    assert_eq!(Token::IntLit(0), Token::IntLit(0));
    assert_eq!(Token::IntLit(42), Token::IntLit(42));
    assert_eq!(Token::IntLit(-1), Token::IntLit(-1));
    assert_eq!(Token::IntLit(i64::MAX), Token::IntLit(i64::MAX));
}

#[test]
fn test_token_neq_intlit_different_value() {
    assert_ne!(Token::IntLit(0), Token::IntLit(1));
    assert_ne!(Token::IntLit(10), Token::IntLit(11));
}

#[test]
fn test_token_eq_floatlit_same_value() {
    assert_eq!(Token::FloatLit(1.0), Token::FloatLit(1.0));
    assert_eq!(Token::FloatLit(0.0), Token::FloatLit(0.0));
    assert_eq!(Token::FloatLit(3.14), Token::FloatLit(3.14));
}

#[test]
fn test_token_neq_floatlit_different_value() {
    assert_ne!(Token::FloatLit(1.0), Token::FloatLit(2.0));
}

#[test]
fn test_token_eq_stringlit_same_value() {
    assert_eq!(Token::StringLit("hello".into()), Token::StringLit("hello".into()));
    assert_eq!(Token::StringLit(String::new()), Token::StringLit(String::new()));
}

#[test]
fn test_token_neq_stringlit_different_value() {
    assert_ne!(Token::StringLit("hello".into()), Token::StringLit("world".into()));
    assert_ne!(Token::StringLit("a".into()), Token::StringLit(String::new()));
}

#[test]
fn test_token_eq_boolit_same_value() {
    assert_eq!(Token::BoolLit(true), Token::BoolLit(true));
    assert_eq!(Token::BoolLit(false), Token::BoolLit(false));
}

#[test]
fn test_token_neq_boolit_different_value() {
    assert_ne!(Token::BoolLit(true), Token::BoolLit(false));
}

#[test]
fn test_token_eq_ident_same_value() {
    assert_eq!(Token::Ident("foo".into()), Token::Ident("foo".into()));
    assert_eq!(Token::Ident("_private".into()), Token::Ident("_private".into()));
}

#[test]
fn test_token_neq_ident_different_value() {
    assert_ne!(Token::Ident("foo".into()), Token::Ident("bar".into()));
}

#[test]
fn test_token_eq_annotation_same_value() {
    assert_eq!(Token::Annotation("export".into()), Token::Annotation("export".into()));
}

#[test]
fn test_token_neq_annotation_different_value() {
    assert_ne!(Token::Annotation("export".into()), Token::Annotation("tool".into()));
}

#[test]
fn test_token_neq_different_variants() {
    assert_ne!(Token::IntLit(1), Token::FloatLit(1.0));
    assert_ne!(Token::Func, Token::Var);
    assert_ne!(Token::Plus, Token::Minus);
    assert_ne!(Token::Ident("if".into()), Token::If);
    assert_ne!(Token::BoolLit(true), Token::Null);
    assert_ne!(Token::Eq, Token::EqEq);
    assert_ne!(Token::Star, Token::StarStar);
    assert_ne!(Token::Lt, Token::LtEq);
    assert_ne!(Token::Gt, Token::GtEq);
    assert_ne!(Token::Dot, Token::DotDot);
    assert_ne!(Token::Colon, Token::ColonEq);
}

// ── Clone ─────────────────────────────────────────────────────────────────

#[test]
fn test_token_clone_unit_variant() {
    assert_eq!(Token::Func.clone(), Token::Func);
    assert_eq!(Token::Eof.clone(), Token::Eof);
    assert_eq!(Token::Plus.clone(), Token::Plus);
}

#[test]
fn test_token_clone_payload_variant() {
    assert_eq!(Token::IntLit(99).clone(), Token::IntLit(99));
    assert_eq!(Token::FloatLit(2.5).clone(), Token::FloatLit(2.5));
    assert_eq!(Token::StringLit("x".into()).clone(), Token::StringLit("x".into()));
    assert_eq!(Token::BoolLit(false).clone(), Token::BoolLit(false));
    assert_eq!(Token::Ident("y".into()).clone(), Token::Ident("y".into()));
    assert_eq!(
        Token::Annotation("onready".into()).clone(),
        Token::Annotation("onready".into()),
    );
}
