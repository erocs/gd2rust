use super::*;

#[test]
fn test_const_declaration_emitted() {
    let src = full_pipeline("extends Node\nconst MAX_HEALTH = 100\n");
    assert!(
        src.source.contains("MAX_HEALTH"),
        "expected 'MAX_HEALTH' in source:\n{}", src.source
    );
}
