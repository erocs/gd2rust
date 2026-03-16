//! Exhaustive unit tests for the `lexer` module.
//!
//! Each sub-module targets one area of the public API. Tests are written
//! against the specification in `docs/api/lexer.md` and are expected to
//! fail to compile until the implementation exists (TDD / spec-first workflow).

use std::path::PathBuf;
use super::{lex, Token, LexError};
use crate::shared::{Span, Spanned, DiagnosticLevel};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

fn test_file() -> PathBuf {
    PathBuf::from("test.gd")
}

/// Lex `source` with `test.gd` as the file; panic on any error.
/// Returns token kinds only (discards spans).
fn tokens(source: &str) -> Vec<Token> {
    let (spanned, errors) = lex(source, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    spanned.into_iter().map(|s| s.value).collect()
}

/// Lex `source` and return full Spanned tokens; panic on any error.
fn spanned_tokens(source: &str) -> Vec<Spanned<Token>> {
    let (spanned, errors) = lex(source, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    spanned
}

/// Lex `source` and return (token kinds, errors).
fn lex_test(source: &str) -> (Vec<Token>, Vec<LexError>) {
    let (spanned, errors) = lex(source, test_file());
    (spanned.into_iter().map(|s| s.value).collect(), errors)
}

// ─────────────────────────────────────────────────────────────────────────────
// Token — derive traits (Debug, Clone, PartialEq)
// ─────────────────────────────────────────────────────────────────────────────

mod token_derive_tests {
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
}

// ─────────────────────────────────────────────────────────────────────────────
// LexError
// ─────────────────────────────────────────────────────────────────────────────

mod lex_error_tests {
    use super::*;

    fn any_lex_error() -> LexError {
        let (_, errors) = lex("`", test_file());
        assert!(!errors.is_empty(), "backtick should produce a lex error");
        errors.into_iter().next().unwrap()
    }

    #[test]
    fn test_lex_error_has_non_empty_message() {
        let e = any_lex_error();
        assert!(!e.message.is_empty());
    }

    #[test]
    fn test_lex_error_has_span_field() {
        let e = any_lex_error();
        let _span: &Span = &e.span;
    }

    #[test]
    fn test_lex_error_span_file_matches_lex_argument() {
        let e = any_lex_error();
        assert_eq!(e.span.file, test_file());
    }

    #[test]
    fn test_lex_error_span_file_matches_custom_path() {
        let file = PathBuf::from("res://player.gd");
        let (_, errors) = lex("`", file.clone());
        assert!(!errors.is_empty());
        assert_eq!(errors[0].span.file, file);
    }

    #[test]
    fn test_lex_error_into_diagnostic_level_is_error() {
        let e = any_lex_error();
        let d = e.into_diagnostic();
        assert_eq!(d.level, DiagnosticLevel::Error);
    }

    #[test]
    fn test_lex_error_into_diagnostic_message_matches_error_message() {
        let (_, errors) = lex("`", test_file());
        let expected_msg = errors[0].message.clone();
        let d = errors.into_iter().next().unwrap().into_diagnostic();
        assert_eq!(d.message, expected_msg);
    }

    #[test]
    fn test_lex_error_into_diagnostic_span_matches_error_span() {
        let (_, errors) = lex("`", test_file());
        let expected_span = errors[0].span.clone();
        let d = errors.into_iter().next().unwrap().into_diagnostic();
        assert_eq!(d.span, expected_span);
    }

    #[test]
    fn test_lex_error_clone_eq() {
        let e = any_lex_error();
        assert_eq!(e.clone(), e);
    }

    #[test]
    fn test_lex_error_partial_eq_same_error() {
        let (_, errors) = lex("`", test_file());
        let a = errors[0].clone();
        let b = errors[0].clone();
        assert_eq!(a, b);
    }

    #[test]
    fn test_lex_error_debug() {
        let e = any_lex_error();
        let s = format!("{e:?}");
        assert!(!s.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// lex() contract
// ─────────────────────────────────────────────────────────────────────────────

mod lex_contract_tests {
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
}

// ─────────────────────────────────────────────────────────────────────────────
// Keywords
// ─────────────────────────────────────────────────────────────────────────────

mod keyword_tests {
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
}

// ─────────────────────────────────────────────────────────────────────────────
// Literals
// ─────────────────────────────────────────────────────────────────────────────

mod literal_tests {
    use super::*;

    // ── Integer literals ──────────────────────────────────────────────────────

    #[test]
    fn test_lex_int_zero() {
        assert_eq!(tokens("0"), vec![Token::IntLit(0), Token::Eof]);
    }

    #[test]
    fn test_lex_int_single_digit() {
        assert_eq!(tokens("7"), vec![Token::IntLit(7), Token::Eof]);
    }

    #[test]
    fn test_lex_int_multi_digit() {
        assert_eq!(tokens("42"), vec![Token::IntLit(42), Token::Eof]);
    }

    #[test]
    fn test_lex_int_large() {
        assert_eq!(tokens("1000000"), vec![Token::IntLit(1_000_000), Token::Eof]);
    }

    #[test]
    fn test_lex_int_hex_lowercase() {
        assert_eq!(tokens("0xff"), vec![Token::IntLit(255), Token::Eof]);
    }

    #[test]
    fn test_lex_int_hex_uppercase() {
        assert_eq!(tokens("0xFF"), vec![Token::IntLit(255), Token::Eof]);
    }

    #[test]
    fn test_lex_int_hex_multi_digit() {
        assert_eq!(tokens("0x1A2B"), vec![Token::IntLit(0x1A2B), Token::Eof]);
    }

    #[test]
    fn test_lex_int_binary() {
        assert_eq!(tokens("0b1010"), vec![Token::IntLit(0b1010), Token::Eof]);
    }

    #[test]
    fn test_lex_int_binary_ones_zeros() {
        assert_eq!(tokens("0b0001"), vec![Token::IntLit(1), Token::Eof]);
    }

    #[test]
    fn test_lex_int_with_underscores() {
        assert_eq!(tokens("1_000_000"), vec![Token::IntLit(1_000_000), Token::Eof]);
    }

    // ── Float literals ────────────────────────────────────────────────────────

    #[test]
    fn test_lex_float_basic() {
        assert_eq!(tokens("1.0"), vec![Token::FloatLit(1.0), Token::Eof]);
    }

    #[test]
    fn test_lex_float_pi() {
        assert_eq!(tokens("3.14"), vec![Token::FloatLit(3.14), Token::Eof]);
    }

    #[test]
    fn test_lex_float_zero() {
        assert_eq!(tokens("0.0"), vec![Token::FloatLit(0.0), Token::Eof]);
    }

    #[test]
    fn test_lex_float_scientific_notation() {
        assert_eq!(tokens("1e10"), vec![Token::FloatLit(1e10), Token::Eof]);
    }

    #[test]
    fn test_lex_float_scientific_with_decimal() {
        assert_eq!(tokens("1.5e3"), vec![Token::FloatLit(1.5e3), Token::Eof]);
    }

    #[test]
    fn test_lex_float_negative_exponent() {
        assert_eq!(tokens("1.5e-3"), vec![Token::FloatLit(1.5e-3), Token::Eof]);
    }

    // ── String literals ───────────────────────────────────────────────────────

    #[test]
    fn test_lex_string_double_quotes() {
        let (toks, errors) = lex(r#""hello world""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("hello world".into()));
    }

    #[test]
    fn test_lex_string_single_quotes() {
        let (toks, errors) = lex("'hello'", test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("hello".into()));
    }

    #[test]
    fn test_lex_string_empty_double_quotes() {
        let (toks, errors) = lex(r#""""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit(String::new()));
    }

    #[test]
    fn test_lex_string_empty_single_quotes() {
        let (toks, errors) = lex("''", test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit(String::new()));
    }

    #[test]
    fn test_lex_string_escape_newline() {
        let (toks, errors) = lex(r#""\n""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("\n".into()));
    }

    #[test]
    fn test_lex_string_escape_tab() {
        let (toks, errors) = lex(r#""\t""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("\t".into()));
    }

    #[test]
    fn test_lex_string_escape_backslash() {
        let (toks, errors) = lex(r#""\\""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("\\".into()));
    }

    #[test]
    fn test_lex_string_escape_double_quote() {
        let (toks, errors) = lex(r#""\"""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("\"".into()));
    }

    #[test]
    fn test_lex_string_escape_carriage_return() {
        let (toks, errors) = lex(r#""\r""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("\r".into()));
    }

    #[test]
    fn test_lex_string_escape_backspace() {
        let (toks, errors) = lex(r#""\b""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("\x08".into()));
    }

    #[test]
    fn test_lex_string_escape_unicode_codepoint() {
        // \u{0041} is Unicode code point U+0041 = 'A'
        let (toks, errors) = lex(r#""\u{0041}""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("A".into()));
    }

    #[test]
    fn test_lex_string_invalid_escape_produces_error() {
        // \q is not a valid GDScript escape sequence
        let (_, errors) = lex(r#""\q""#, test_file());
        assert!(!errors.is_empty(), "invalid escape sequence \\q should produce a LexError");
    }

    #[test]
    fn test_lex_string_spec_example() {
        // From the spec example
        let (toks, errors) = lex(r#""hello world""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("hello world".into()));
    }

    #[test]
    fn test_lex_string_with_spaces() {
        let (toks, errors) = lex(r#""hello GDScript world""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(toks[0].value, Token::StringLit("hello GDScript world".into()));
    }

    // ── Bool literals ─────────────────────────────────────────────────────────

    #[test]
    fn test_lex_bool_true() {
        assert_eq!(tokens("true"), vec![Token::BoolLit(true), Token::Eof]);
    }

    #[test]
    fn test_lex_bool_false() {
        assert_eq!(tokens("false"), vec![Token::BoolLit(false), Token::Eof]);
    }

    #[test]
    fn test_lex_bool_true_case_sensitive() {
        // "True" is an identifier, not a bool literal
        assert_eq!(tokens("True"), vec![Token::Ident("True".into()), Token::Eof]);
    }

    #[test]
    fn test_lex_bool_false_case_sensitive() {
        assert_eq!(tokens("False"), vec![Token::Ident("False".into()), Token::Eof]);
    }

    // ── Null literal ──────────────────────────────────────────────────────────

    #[test]
    fn test_lex_null() {
        assert_eq!(tokens("null"), vec![Token::Null, Token::Eof]);
    }

    #[test]
    fn test_lex_null_case_sensitive() {
        assert_eq!(tokens("Null"), vec![Token::Ident("Null".into()), Token::Eof]);
    }

    #[test]
    fn test_lex_null_uppercase_is_ident() {
        assert_eq!(tokens("NULL"), vec![Token::Ident("NULL".into()), Token::Eof]);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Identifiers and Annotations
// ─────────────────────────────────────────────────────────────────────────────

mod ident_annotation_tests {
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
            assert!(!name.starts_with('@'));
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
}

// ─────────────────────────────────────────────────────────────────────────────
// Operators
// ─────────────────────────────────────────────────────────────────────────────

mod operator_tests {
    use super::*;

    // ── Arithmetic ────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_plus() {
        assert_eq!(tokens("+"), vec![Token::Plus, Token::Eof]);
    }

    #[test]
    fn test_lex_minus() {
        assert_eq!(tokens("-"), vec![Token::Minus, Token::Eof]);
    }

    #[test]
    fn test_lex_star() {
        assert_eq!(tokens("*"), vec![Token::Star, Token::Eof]);
    }

    #[test]
    fn test_lex_slash() {
        assert_eq!(tokens("/"), vec![Token::Slash, Token::Eof]);
    }

    #[test]
    fn test_lex_percent() {
        assert_eq!(tokens("%"), vec![Token::Percent, Token::Eof]);
    }

    #[test]
    fn test_lex_starstar_power() {
        assert_eq!(tokens("**"), vec![Token::StarStar, Token::Eof]);
    }

    #[test]
    fn test_lex_starstar_not_two_stars() {
        // ** is a single token, not two Star tokens
        let toks = tokens("**");
        assert_eq!(toks.len(), 2); // StarStar + Eof
        assert_eq!(toks[0], Token::StarStar);
    }

    // ── Bitwise ───────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_amp_bitwise_and() {
        assert_eq!(tokens("&"), vec![Token::Amp, Token::Eof]);
    }

    #[test]
    fn test_lex_pipe_bitwise_or() {
        assert_eq!(tokens("|"), vec![Token::Pipe, Token::Eof]);
    }

    #[test]
    fn test_lex_caret_bitwise_xor() {
        assert_eq!(tokens("^"), vec![Token::Caret, Token::Eof]);
    }

    #[test]
    fn test_lex_tilde_bitwise_not() {
        assert_eq!(tokens("~"), vec![Token::Tilde, Token::Eof]);
    }

    #[test]
    fn test_lex_ltlt_left_shift() {
        assert_eq!(tokens("<<"), vec![Token::LtLt, Token::Eof]);
    }

    #[test]
    fn test_lex_gtgt_right_shift() {
        assert_eq!(tokens(">>"), vec![Token::GtGt, Token::Eof]);
    }

    #[test]
    fn test_lex_ltlt_not_two_lt() {
        let toks = tokens("<<");
        assert_eq!(toks[0], Token::LtLt);
        assert_ne!(toks[0], Token::Lt);
    }

    // ── Comparison ────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_eqeq_equality() {
        assert_eq!(tokens("=="), vec![Token::EqEq, Token::Eof]);
    }

    #[test]
    fn test_lex_bangeq_inequality() {
        assert_eq!(tokens("!="), vec![Token::BangEq, Token::Eof]);
    }

    #[test]
    fn test_lex_lt_less_than() {
        assert_eq!(tokens("<"), vec![Token::Lt, Token::Eof]);
    }

    #[test]
    fn test_lex_gt_greater_than() {
        assert_eq!(tokens(">"), vec![Token::Gt, Token::Eof]);
    }

    #[test]
    fn test_lex_lteq_less_or_equal() {
        assert_eq!(tokens("<="), vec![Token::LtEq, Token::Eof]);
    }

    #[test]
    fn test_lex_gteq_greater_or_equal() {
        assert_eq!(tokens(">="), vec![Token::GtEq, Token::Eof]);
    }

    #[test]
    fn test_lex_lteq_not_two_tokens() {
        // <= is a single token, not < then =
        let toks = tokens("<=");
        assert_eq!(toks[0], Token::LtEq);
    }

    // ── Assignment ────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_eq_assign() {
        assert_eq!(tokens("="), vec![Token::Eq, Token::Eof]);
    }

    #[test]
    fn test_lex_pluseq_add_assign() {
        assert_eq!(tokens("+="), vec![Token::PlusEq, Token::Eof]);
    }

    #[test]
    fn test_lex_minuseq_sub_assign() {
        assert_eq!(tokens("-="), vec![Token::MinusEq, Token::Eof]);
    }

    #[test]
    fn test_lex_stareq_mul_assign() {
        assert_eq!(tokens("*="), vec![Token::StarEq, Token::Eof]);
    }

    #[test]
    fn test_lex_slasheq_div_assign() {
        assert_eq!(tokens("/="), vec![Token::SlashEq, Token::Eof]);
    }

    #[test]
    fn test_lex_percenteq_mod_assign() {
        assert_eq!(tokens("%="), vec![Token::PercentEq, Token::Eof]);
    }

    #[test]
    fn test_lex_ampeq_bitand_assign() {
        assert_eq!(tokens("&="), vec![Token::AmpEq, Token::Eof]);
    }

    #[test]
    fn test_lex_pipeeq_bitor_assign() {
        assert_eq!(tokens("|="), vec![Token::PipeEq, Token::Eof]);
    }

    #[test]
    fn test_lex_careteq_bitxor_assign() {
        assert_eq!(tokens("^="), vec![Token::CaretEq, Token::Eof]);
    }

    // ── Multi-char operator disambiguation ───────────────────────────────────

    #[test]
    fn test_lex_eq_vs_eqeq_are_different_tokens() {
        let single = tokens("=");
        let double = tokens("==");
        assert_eq!(single[0], Token::Eq);
        assert_eq!(double[0], Token::EqEq);
        assert_ne!(single[0], double[0]);
    }

    #[test]
    fn test_lex_lt_vs_lteq_vs_ltlt_disambiguation() {
        assert_eq!(tokens("<")[0], Token::Lt);
        assert_eq!(tokens("<=")[0], Token::LtEq);
        assert_eq!(tokens("<<")[0], Token::LtLt);
    }

    #[test]
    fn test_lex_gt_vs_gteq_vs_gtgt_disambiguation() {
        assert_eq!(tokens(">")[0], Token::Gt);
        assert_eq!(tokens(">=")[0], Token::GtEq);
        assert_eq!(tokens(">>")[0], Token::GtGt);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Delimiters
// ─────────────────────────────────────────────────────────────────────────────

mod delimiter_tests {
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
        assert!(toks.contains(&Token::Percent));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Structure tokens — Newline, Indent, Dedent, Nl, Eof
// ─────────────────────────────────────────────────────────────────────────────

mod structure_token_tests {
    use super::*;

    // ── Spec example (if/pass) ────────────────────────────────────────────────

    #[test]
    fn test_lex_indent_dedent_spec_example() {
        // Verbatim from the spec
        assert_eq!(
            tokens("if true:\n    pass\n"),
            vec![
                Token::If, Token::BoolLit(true), Token::Colon, Token::Newline,
                Token::Indent,
                Token::Pass, Token::Newline,
                Token::Dedent,
                Token::Eof,
            ]
        );
    }

    // ── Newline ───────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_newline_at_end_of_statement() {
        let toks = tokens("var x = 5\n");
        assert!(toks.contains(&Token::Newline), "expected Newline token");
    }

    #[test]
    fn test_lex_newline_before_eof() {
        let toks = tokens("pass\n");
        let newline_pos = toks.iter().position(|t| *t == Token::Newline).unwrap();
        let eof_pos = toks.iter().position(|t| *t == Token::Eof).unwrap();
        assert!(newline_pos < eof_pos);
    }

    #[test]
    fn test_lex_no_newline_without_trailing_newline() {
        // "func" with no trailing newline — no Newline token
        assert_eq!(tokens("func"), vec![Token::Func, Token::Eof]);
    }

    // ── Blank lines → Nl ─────────────────────────────────────────────────────

    #[test]
    fn test_lex_blank_line_produces_nl_not_newline() {
        // A blank line between two statements should produce Nl (not Newline)
        let toks = tokens("var x = 1\n\nvar y = 2\n");
        // The blank line's token must be Nl, not Newline
        let has_nl = toks.contains(&Token::Nl);
        assert!(has_nl, "expected Nl token for blank line; tokens: {toks:?}");
    }

    #[test]
    fn test_lex_blank_line_nl_is_not_statement_boundary() {
        // Nl is distinct from Newline (not a statement boundary)
        assert_ne!(Token::Nl, Token::Newline);
    }

    // ── Line continuation → Nl ────────────────────────────────────────────────

    #[test]
    fn test_lex_line_continuation_produces_nl() {
        // Backslash + newline is a continuation, not a statement boundary
        let toks = tokens("var x = 1 + \\\n    2\n");
        assert!(
            toks.contains(&Token::Nl),
            "expected Nl for line continuation; tokens: {toks:?}"
        );
        // Must not be a Newline (statement boundary) where the backslash was
        // The final \n after 2 is the only Newline
    }

    #[test]
    fn test_lex_line_continuation_operands_present() {
        let toks = tokens("var x = 1 + \\\n    2\n");
        assert!(toks.contains(&Token::IntLit(1)));
        assert!(toks.contains(&Token::Plus));
        assert!(toks.contains(&Token::IntLit(2)));
    }

    // ── Indent ────────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_indent_token_on_deeper_block() {
        let toks = tokens("if true:\n    pass\n");
        assert!(toks.contains(&Token::Indent));
    }

    #[test]
    fn test_lex_indent_follows_newline() {
        let toks = tokens("if true:\n    pass\n");
        let newline_pos = toks.iter().position(|t| *t == Token::Newline).unwrap();
        let indent_pos = toks.iter().position(|t| *t == Token::Indent).unwrap();
        assert!(indent_pos > newline_pos, "Indent should come after the Newline");
    }

    // ── Dedent ────────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_dedent_token_on_leaving_block() {
        let toks = tokens("if true:\n    pass\n");
        assert!(toks.contains(&Token::Dedent));
    }

    #[test]
    fn test_lex_dedent_before_eof() {
        let toks = tokens("if true:\n    pass\n");
        let dedent_pos = toks.iter().position(|t| *t == Token::Dedent).unwrap();
        let eof_pos = toks.iter().position(|t| *t == Token::Eof).unwrap();
        assert!(dedent_pos < eof_pos);
    }

    // ── Eof ───────────────────────────────────────────────────────────────────

    #[test]
    fn test_lex_eof_is_last_token() {
        let toks = tokens("var x = 1\n");
        assert_eq!(*toks.last().unwrap(), Token::Eof);
    }

    #[test]
    fn test_lex_only_one_eof_token() {
        let toks = tokens("func foo():\n    pass\n");
        let eof_count = toks.iter().filter(|t| **t == Token::Eof).count();
        assert_eq!(eof_count, 1);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Indentation
// ─────────────────────────────────────────────────────────────────────────────

mod indentation_tests {
    use super::*;

    #[test]
    fn test_lex_single_level_indent_dedent_balanced() {
        let toks = tokens("if true:\n    pass\n");
        let indent_count = toks.iter().filter(|t| **t == Token::Indent).count();
        let dedent_count = toks.iter().filter(|t| **t == Token::Dedent).count();
        assert_eq!(indent_count, dedent_count, "indent/dedent must be balanced");
    }

    #[test]
    fn test_lex_two_level_nesting_balanced() {
        let src = "if true:\n    if false:\n        pass\n";
        let toks = tokens(src);
        let indent_count = toks.iter().filter(|t| **t == Token::Indent).count();
        let dedent_count = toks.iter().filter(|t| **t == Token::Dedent).count();
        assert_eq!(indent_count, 2);
        assert_eq!(dedent_count, 2);
    }

    #[test]
    fn test_lex_func_body_indent_dedent_balanced() {
        let src = "func foo():\n    var x = 1\n    return x\n";
        let toks = tokens(src);
        let indent_count = toks.iter().filter(|t| **t == Token::Indent).count();
        let dedent_count = toks.iter().filter(|t| **t == Token::Dedent).count();
        assert_eq!(indent_count, dedent_count);
    }

    #[test]
    fn test_lex_no_indent_for_flat_code() {
        let src = "var x = 1\nvar y = 2\n";
        let toks = tokens(src);
        assert!(!toks.contains(&Token::Indent), "flat code should have no Indent");
        assert!(!toks.contains(&Token::Dedent), "flat code should have no Dedent");
    }

    #[test]
    fn test_lex_multiple_statements_at_same_indent_no_extra_indents() {
        let src = "if true:\n    var a = 1\n    var b = 2\n    pass\n";
        let toks = tokens(src);
        let indent_count = toks.iter().filter(|t| **t == Token::Indent).count();
        let dedent_count = toks.iter().filter(|t| **t == Token::Dedent).count();
        assert_eq!(indent_count, 1, "only one indent level entered");
        assert_eq!(dedent_count, 1, "only one indent level exited");
    }

    #[test]
    fn test_lex_dedent_multiple_levels_at_once() {
        // Jump from 2 levels back to 0 — should emit 2 Dedent tokens
        let src = "if true:\n    if false:\n        pass\nx = 1\n";
        let toks = tokens(src);
        let dedent_count = toks.iter().filter(|t| **t == Token::Dedent).count();
        assert_eq!(dedent_count, 2, "dedent back 2 levels should emit 2 Dedent tokens");
    }

    #[test]
    fn test_lex_unbalanced_indent_produces_error() {
        // Indenting without a prior block-opening colon is invalid
        let (_, errors) = lex("    pass\n", test_file());
        assert!(!errors.is_empty(), "unexpected indentation should produce an error");
    }

    #[test]
    fn test_lex_indent_error_recovery_subsequent_tokens_still_emitted() {
        // After a bad-indentation LexError, valid tokens on following lines must still appear.
        let (toks, errors) = lex("    pass\nvar x = 1\n", test_file());
        assert!(!errors.is_empty(), "bad indent should produce an error");
        assert!(
            toks.iter().any(|t| t.value == Token::Var),
            "Var token should still be emitted after indentation error",
        );
        assert!(
            toks.iter().any(|t| t.value == Token::Ident("x".into())),
            "Ident(x) should still be emitted after indentation error",
        );
    }

    #[test]
    fn test_lex_dedent_in_order_deepest_first() {
        let src = "if true:\n    if false:\n        pass\n";
        let toks = tokens(src);
        // First Dedent unwinds the inner block, second the outer
        let indent_positions: Vec<_> = toks
            .iter()
            .enumerate()
            .filter_map(|(i, t)| if *t == Token::Indent { Some(i) } else { None })
            .collect();
        let dedent_positions: Vec<_> = toks
            .iter()
            .enumerate()
            .filter_map(|(i, t)| if *t == Token::Dedent { Some(i) } else { None })
            .collect();
        // Last indent should be undone first
        assert!(dedent_positions[0] > indent_positions[1]);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Comments
// ─────────────────────────────────────────────────────────────────────────────

mod comment_tests {
    use super::*;

    #[test]
    fn test_lex_inline_comment_stripped() {
        // Comment text should not appear as Ident tokens
        let toks = tokens("var x = 5 # this is x\n");
        let has_comment_ident = toks.iter().any(|t| {
            matches!(t, Token::Ident(s) if s == "this" || s == "is")
        });
        assert!(!has_comment_ident, "comment words must not become Ident tokens");
    }

    #[test]
    fn test_lex_inline_comment_does_not_affect_preceding_tokens() {
        let toks = tokens("var x = 5 # comment\n");
        assert!(toks.contains(&Token::Var));
        assert!(toks.contains(&Token::Ident("x".into())));
        assert!(toks.contains(&Token::Eq));
        assert!(toks.contains(&Token::IntLit(5)));
    }

    #[test]
    fn test_lex_whole_line_comment_does_not_produce_ident_tokens() {
        let toks = tokens("# this entire line is a comment\n");
        let has_ident = toks.iter().any(|t| matches!(t, Token::Ident(_)));
        assert!(!has_ident, "whole-line comment should not produce Ident tokens");
    }

    #[test]
    fn test_lex_comment_does_not_produce_keyword_tokens() {
        // Keywords inside a comment must not be tokenised
        let toks = tokens("# func var if\n");
        assert!(!toks.contains(&Token::Func));
        assert!(!toks.contains(&Token::Var));
        assert!(!toks.contains(&Token::If));
    }

    #[test]
    fn test_lex_comment_between_statements_does_not_disrupt_flow() {
        let toks = tokens("var x = 1\n# comment\nvar y = 2\n");
        assert!(toks.contains(&Token::Var));
        assert!(toks.contains(&Token::Ident("x".into())));
        assert!(toks.contains(&Token::Ident("y".into())));
    }

    #[test]
    fn test_lex_hash_in_string_is_not_comment() {
        let (spanned, errors) = lex(r#""hello # world""#, test_file());
        assert!(errors.is_empty());
        assert_eq!(spanned[0].value, Token::StringLit("hello # world".into()));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Spans
// ─────────────────────────────────────────────────────────────────────────────

mod span_tests {
    use super::*;

    #[test]
    fn test_span_line_is_one_based_for_first_token() {
        let spanned = spanned_tokens("var");
        assert_eq!(spanned[0].span.line, 1);
    }

    #[test]
    fn test_span_col_is_one_based_for_first_token() {
        let spanned = spanned_tokens("var");
        assert_eq!(spanned[0].span.col, 1);
    }

    #[test]
    fn test_span_col_advances_within_line() {
        // "var x" — 'var' at col 1, 'x' at col 5
        let spanned = spanned_tokens("var x");
        let var_tok = spanned.iter().find(|t| t.value == Token::Var).unwrap();
        let ident_tok = spanned.iter().find(|t| t.value == Token::Ident("x".into())).unwrap();
        assert!(ident_tok.span.col > var_tok.span.col);
    }

    #[test]
    fn test_span_line_advances_across_newlines() {
        let spanned = spanned_tokens("var x = 1\nvar y = 2\n");
        let first_var = spanned.iter().find(|t| t.value == Token::Var).unwrap();
        let second_var = spanned.iter().filter(|t| t.value == Token::Var).nth(1).unwrap();
        assert!(second_var.span.line > first_var.span.line);
    }

    #[test]
    fn test_span_len_for_keyword_var() {
        let spanned = spanned_tokens("var");
        let var_tok = spanned.iter().find(|t| t.value == Token::Var).unwrap();
        assert_eq!(var_tok.span.len, 3); // "var" is 3 chars
    }

    #[test]
    fn test_span_len_for_keyword_func() {
        let spanned = spanned_tokens("func");
        let func_tok = spanned.iter().find(|t| t.value == Token::Func).unwrap();
        assert_eq!(func_tok.span.len, 4); // "func" is 4 chars
    }

    #[test]
    fn test_span_len_for_ident_matches_name_length() {
        let spanned = spanned_tokens("hello");
        let ident_tok = spanned
            .iter()
            .find(|t| t.value == Token::Ident("hello".into()))
            .unwrap();
        assert_eq!(ident_tok.span.len, 5);
    }

    #[test]
    fn test_span_len_for_two_char_operator() {
        let spanned = spanned_tokens("==");
        let eqeq_tok = spanned.iter().find(|t| t.value == Token::EqEq).unwrap();
        assert_eq!(eqeq_tok.span.len, 2);
    }

    #[test]
    fn test_span_len_for_single_char_operator() {
        let spanned = spanned_tokens("+");
        let plus_tok = spanned.iter().find(|t| t.value == Token::Plus).unwrap();
        assert_eq!(plus_tok.span.len, 1);
    }

    #[test]
    fn test_span_file_matches_argument_test_gd() {
        let spanned = spanned_tokens("func foo");
        for tok in &spanned {
            assert_eq!(tok.span.file, PathBuf::from("test.gd"));
        }
    }

    #[test]
    fn test_span_file_matches_argument_custom_path() {
        let file = PathBuf::from("res://scripts/enemy.gd");
        let (spanned, _) = lex("var hp = 100\n", file.clone());
        for tok in &spanned {
            assert_eq!(tok.span.file, file);
        }
    }

    #[test]
    fn test_span_first_token_on_line_2_has_line_2() {
        let spanned = spanned_tokens("pass\nreturn\n");
        let return_tok = spanned.iter().find(|t| t.value == Token::Return).unwrap();
        assert_eq!(return_tok.span.line, 2);
    }

    #[test]
    fn test_span_col_resets_to_one_on_new_line() {
        let spanned = spanned_tokens("pass\nreturn\n");
        let return_tok = spanned.iter().find(|t| t.value == Token::Return).unwrap();
        assert_eq!(return_tok.span.col, 1);
    }

    #[test]
    fn test_span_annotation_at_column_includes_at_sign() {
        // @export starts at col 1; the span should cover the whole "@export" token
        let spanned = spanned_tokens("@export");
        let ann_tok = spanned
            .iter()
            .find(|t| t.value == Token::Annotation("export".into()))
            .unwrap();
        assert_eq!(ann_tok.span.col, 1);
        assert!(ann_tok.span.len >= 7); // "@export" is 7 chars
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Error recovery
// ─────────────────────────────────────────────────────────────────────────────

mod error_recovery_tests {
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
        assert!(toks.contains(&Token::Var));
    }

    #[test]
    fn test_lex_invalid_char_stream_still_contains_ident() {
        let (toks, _) = lex_test("var x = `");
        assert!(toks.contains(&Token::Ident("x".into())));
    }

    #[test]
    fn test_lex_invalid_char_stream_still_contains_eq() {
        let (toks, _) = lex_test("var x = `");
        assert!(toks.contains(&Token::Eq));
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
        assert!(!errors.is_empty());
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
        assert!(!errors.is_empty());
        assert_eq!(errors[0].span.line, 1);
        assert_eq!(errors[0].span.col, 9);
    }

    #[test]
    fn test_lex_unterminated_string_produces_error() {
        let (_, errors) = lex(r#""unterminated"#, test_file());
        assert!(!errors.is_empty());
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
        assert!(!errors.is_empty());
        assert!(toks.iter().any(|t| *t == Token::Func));
        assert!(toks.iter().any(|t| *t == Token::Var));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Integration — realistic GDScript snippets
// ─────────────────────────────────────────────────────────────────────────────

mod integration_tests {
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
        assert!(toks.contains(&Token::If));
        assert!(toks.contains(&Token::Elif));
        assert!(toks.contains(&Token::Else));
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
}
