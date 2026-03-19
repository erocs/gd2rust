use super::*;

#[test]
fn test_lex_ident_simple() {
    assert_eq!(tokens("foo"), vec![Token::Ident("foo".into()), Token::Eof]);
}

#[test]
fn test_lex_ident_underscore_prefix() {
    assert_eq!(tokens("_private"), vec![Token::Ident("_private".into()), Token::Eof]);
}

#[test]
fn test_lex_ident_single_underscore() {
    assert_eq!(tokens("_"), vec![Token::Ident("_".into()), Token::Eof]);
}

#[test]
fn test_lex_ident_mixed_case() {
    assert_eq!(tokens("MyClass"), vec![Token::Ident("MyClass".into()), Token::Eof]);
}

#[test]
fn test_lex_ident_with_digits() {
    assert_eq!(tokens("player2"), vec![Token::Ident("player2".into()), Token::Eof]);
}

#[test]
fn test_lex_ident_all_caps() {
    assert_eq!(tokens("MAX_SPEED"), vec![Token::Ident("MAX_SPEED".into()), Token::Eof]);
}

#[test]
fn test_lex_ident_preserves_name() {
    let toks = tokens("speedX");
    assert_eq!(toks[0], Token::Ident("speedX".into()));
}

// ── Annotations ───────────────────────────────────────────────────────────

#[test]
fn test_lex_annotation_export() {
    // From the spec example
    assert_eq!(tokens("@export"), vec![Token::Annotation("export".into()), Token::Eof]);
}

#[test]
fn test_lex_annotation_tool() {
    assert_eq!(tokens("@tool"), vec![Token::Annotation("tool".into()), Token::Eof]);
}

#[test]
fn test_lex_annotation_onready() {
    assert_eq!(tokens("@onready"), vec![Token::Annotation("onready".into()), Token::Eof]);
}

#[test]
fn test_lex_annotation_export_range() {
    assert_eq!(
        tokens("@export_range"),
        vec![Token::Annotation("export_range".into()), Token::Eof],
    );
}

#[test]
fn test_lex_annotation_static_unload() {
    assert_eq!(
        tokens("@static_unload"),
        vec![Token::Annotation("static_unload".into()), Token::Eof],
    );
}

#[test]
fn test_lex_annotation_strips_at_sign() {
    // The @ is not included in the stored string
    let toks = tokens("@export");
    if let Token::Annotation(name) = &toks[0] {
        assert_eq!(name, "export");
        assert!(
            !name.starts_with('@'),
            "annotation name should not start with '@'; got: {name:?}",
        );
    } else {
        panic!("expected Annotation token, got {:?}", toks[0]);
    }
}

#[test]
fn test_lex_annotation_before_var() {
    let toks = tokens("@export var speed");
    assert_eq!(toks[0], Token::Annotation("export".into()));
    assert_eq!(toks[1], Token::Var);
    assert_eq!(toks[2], Token::Ident("speed".into()));
}

#[test]
fn test_lex_multiple_annotations_sequential() {
    let toks = tokens("@tool @export");
    assert_eq!(toks[0], Token::Annotation("tool".into()));
    assert_eq!(toks[1], Token::Annotation("export".into()));
}
