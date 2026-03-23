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
    assert!(toks.contains(&Token::Newline), "expected Newline token; tokens: {toks:?}");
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

// ── Line continuation ─────────────────────────────────────────────────────

#[test]
fn test_lex_line_continuation_is_transparent() {
    // Backslash + newline is consumed silently — no Nl or Newline emitted
    // where the backslash was; the continued line joins the logical line.
    let toks = tokens("var x = 1 + \\\n    2\n");
    assert!(
        !toks.contains(&Token::Nl),
        "continuation must not produce Nl; tokens: {toks:?}"
    );
    // The only Newline is the statement-ending one after `2`
    let newline_count = toks.iter().filter(|t| **t == Token::Newline).count();
    assert_eq!(newline_count, 1, "expected exactly one Newline; tokens: {toks:?}");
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
    assert!(toks.contains(&Token::Indent), "expected Indent token; tokens: {toks:?}");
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
    assert!(toks.contains(&Token::Dedent), "expected Dedent token; tokens: {toks:?}");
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
