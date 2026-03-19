use super::*;

fn any_lex_error() -> LexError {
    let (_, errors) = lex("`", test_file());
    assert!(!errors.is_empty(), "backtick should produce a lex error");
    errors.into_iter().next().unwrap()
}

#[test]
fn test_lex_error_has_non_empty_message() {
    let e = any_lex_error();
    assert!(!e.message.is_empty(), "LexError message should not be empty; got: {:?}", e.message);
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
    assert!(!errors.is_empty(), "backtick in res://player.gd should produce a lex error");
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
    assert!(!s.is_empty(), "Debug output for LexError should not be empty");
}
