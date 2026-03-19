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
    assert!(
        ident_tok.span.col > var_tok.span.col,
        "Ident(x) col {} should be greater than Var col {}",
        ident_tok.span.col,
        var_tok.span.col,
    );
}

#[test]
fn test_span_line_advances_across_newlines() {
    let spanned = spanned_tokens("var x = 1\nvar y = 2\n");
    let first_var = spanned.iter().find(|t| t.value == Token::Var).unwrap();
    let second_var = spanned.iter().filter(|t| t.value == Token::Var).nth(1).unwrap();
    assert!(
        second_var.span.line > first_var.span.line,
        "second Var line {} should be greater than first Var line {}",
        second_var.span.line,
        first_var.span.line,
    );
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
    assert!(
        ann_tok.span.len >= 7,
        "@export span.len should be >= 7 (covers \"@export\"); got {}",
        ann_tok.span.len,
    );
}
