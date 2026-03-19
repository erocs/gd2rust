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
