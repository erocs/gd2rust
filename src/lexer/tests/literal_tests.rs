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
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("hello world".into()));
}

#[test]
fn test_lex_string_single_quotes() {
    let (toks, errors) = lex("'hello'", test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("hello".into()));
}

#[test]
fn test_lex_string_empty_double_quotes() {
    let (toks, errors) = lex(r#""""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit(String::new()));
}

#[test]
fn test_lex_string_empty_single_quotes() {
    let (toks, errors) = lex("''", test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit(String::new()));
}

#[test]
fn test_lex_string_escape_newline() {
    let (toks, errors) = lex(r#""\n""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("\n".into()));
}

#[test]
fn test_lex_string_escape_tab() {
    let (toks, errors) = lex(r#""\t""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("\t".into()));
}

#[test]
fn test_lex_string_escape_backslash() {
    let (toks, errors) = lex(r#""\\""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("\\".into()));
}

#[test]
fn test_lex_string_escape_double_quote() {
    let (toks, errors) = lex(r#""\"""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("\"".into()));
}

#[test]
fn test_lex_string_escape_carriage_return() {
    let (toks, errors) = lex(r#""\r""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("\r".into()));
}

#[test]
fn test_lex_string_escape_backspace() {
    let (toks, errors) = lex(r#""\b""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("\x08".into()));
}

#[test]
fn test_lex_string_escape_unicode_codepoint() {
    // \u{0041} is Unicode code point U+0041 = 'A'
    let (toks, errors) = lex(r#""\u{0041}""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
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
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
    assert_eq!(toks[0].value, Token::StringLit("hello world".into()));
}

#[test]
fn test_lex_string_with_spaces() {
    let (toks, errors) = lex(r#""hello GDScript world""#, test_file());
    assert!(errors.is_empty(), "unexpected lex errors: {errors:?}");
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
