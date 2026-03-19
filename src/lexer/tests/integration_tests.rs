use super::*;

#[test]
fn test_lex_var_with_type_annotation() {
    let toks = tokens("var speed: float = 200.0\n");
    assert_eq!(toks[0], Token::Var);
    assert_eq!(toks[1], Token::Ident("speed".into()));
    assert_eq!(toks[2], Token::Colon);
    assert_eq!(toks[3], Token::Ident("float".into()));
    assert_eq!(toks[4], Token::Eq);
    assert_eq!(toks[5], Token::FloatLit(200.0));
}

#[test]
fn test_lex_func_declaration() {
    let toks = tokens("func move(delta: float) -> void:\n    pass\n");
    assert_eq!(toks[0], Token::Func);
    assert_eq!(toks[1], Token::Ident("move".into()));
    assert_eq!(toks[2], Token::LParen);
    assert_eq!(toks[3], Token::Ident("delta".into()));
    assert_eq!(toks[4], Token::Colon);
    assert_eq!(toks[5], Token::Ident("float".into()));
    assert_eq!(toks[6], Token::RParen);
    assert_eq!(toks[7], Token::Arrow);
    assert_eq!(toks[8], Token::Void);
    assert_eq!(toks[9], Token::Colon);
}

#[test]
fn test_lex_class_header() {
    let toks = tokens("extends Node2D\n");
    assert_eq!(toks[0], Token::Extends);
    assert_eq!(toks[1], Token::Ident("Node2D".into()));
}

#[test]
fn test_lex_signal_declaration() {
    let toks = tokens("signal health_changed(new_hp: int)\n");
    assert_eq!(toks[0], Token::Signal);
    assert_eq!(toks[1], Token::Ident("health_changed".into()));
    assert_eq!(toks[2], Token::LParen);
    assert_eq!(toks[3], Token::Ident("new_hp".into()));
    assert_eq!(toks[4], Token::Colon);
    assert_eq!(toks[5], Token::Ident("int".into()));
    assert_eq!(toks[6], Token::RParen);
}

#[test]
fn test_lex_annotation_before_var() {
    let toks = tokens("@export var speed: float\n");
    assert_eq!(toks[0], Token::Annotation("export".into()));
    assert_eq!(toks[1], Token::Var);
    assert_eq!(toks[2], Token::Ident("speed".into()));
}

#[test]
fn test_lex_inferred_assignment_coloneq() {
    let toks = tokens("var x := 42\n");
    assert_eq!(toks[0], Token::Var);
    assert_eq!(toks[1], Token::Ident("x".into()));
    assert_eq!(toks[2], Token::ColonEq);
    assert_eq!(toks[3], Token::IntLit(42));
}

#[test]
fn test_lex_for_loop() {
    let toks = tokens("for i in range(10):\n    pass\n");
    assert_eq!(toks[0], Token::For);
    assert_eq!(toks[1], Token::Ident("i".into()));
    assert_eq!(toks[2], Token::In);
    assert_eq!(toks[3], Token::Ident("range".into()));
}

#[test]
fn test_lex_if_elif_else_keywords_present() {
    let src = "if x > 0:\n    pass\nelif x < 0:\n    pass\nelse:\n    pass\n";
    let toks = tokens(src);
    assert!(toks.contains(&Token::If), "expected If token; tokens: {toks:?}");
    assert!(toks.contains(&Token::Elif), "expected Elif token; tokens: {toks:?}");
    assert!(toks.contains(&Token::Else), "expected Else token; tokens: {toks:?}");
}

#[test]
fn test_lex_method_call_chain() {
    let toks = tokens("self.move_and_slide()\n");
    assert_eq!(toks[0], Token::SelfKw);
    assert_eq!(toks[1], Token::Dot);
    assert_eq!(toks[2], Token::Ident("move_and_slide".into()));
    assert_eq!(toks[3], Token::LParen);
    assert_eq!(toks[4], Token::RParen);
}

#[test]
fn test_lex_range_with_dotdot() {
    let toks = tokens("1..10");
    assert_eq!(toks[0], Token::IntLit(1));
    assert_eq!(toks[1], Token::DotDot);
    assert_eq!(toks[2], Token::IntLit(10));
}

#[test]
fn test_lex_const_declaration() {
    let toks = tokens("const MAX_SPEED: int = 500\n");
    assert_eq!(toks[0], Token::Const);
    assert_eq!(toks[1], Token::Ident("MAX_SPEED".into()));
    assert_eq!(toks[2], Token::Colon);
    assert_eq!(toks[3], Token::Ident("int".into()));
    assert_eq!(toks[4], Token::Eq);
    assert_eq!(toks[5], Token::IntLit(500));
}

#[test]
fn test_lex_enum_declaration() {
    let toks = tokens("enum State { IDLE, WALK, RUN }\n");
    assert_eq!(toks[0], Token::Enum);
    assert_eq!(toks[1], Token::Ident("State".into()));
    assert_eq!(toks[2], Token::LBrace);
    assert_eq!(toks[3], Token::Ident("IDLE".into()));
    assert_eq!(toks[4], Token::Comma);
    assert_eq!(toks[5], Token::Ident("WALK".into()));
}

#[test]
fn test_lex_static_func() {
    let toks = tokens("static func create() -> Node:\n    pass\n");
    assert_eq!(toks[0], Token::Static);
    assert_eq!(toks[1], Token::Func);
    assert_eq!(toks[2], Token::Ident("create".into()));
}

#[test]
fn test_lex_return_with_expression() {
    let toks = tokens("return x * 2\n");
    assert_eq!(toks[0], Token::Return);
    assert_eq!(toks[1], Token::Ident("x".into()));
    assert_eq!(toks[2], Token::Star);
    assert_eq!(toks[3], Token::IntLit(2));
}
