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
    assert!(!toks.contains(&Token::Indent), "flat code should have no Indent; tokens: {toks:?}");
    assert!(!toks.contains(&Token::Dedent), "flat code should have no Dedent; tokens: {toks:?}");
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
