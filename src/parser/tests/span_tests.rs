use super::*;

#[test]
fn test_item_span_has_test_file() {
    let file = parse_str("var x: int\n");
    assert_eq!(file.items[0].span().file, test_file());
}

#[test]
fn test_func_span_has_test_file() {
    let f = first_func("func f():\n    pass\n");
    assert_eq!(f.span.file, test_file());
}

#[test]
fn test_func_span_line_is_1_based() {
    let f = first_func("func f():\n    pass\n");
    assert!(f.span.line >= 1);
}

#[test]
fn test_stmt_span_has_test_file() {
    let f = first_func("func f():\n    pass\n");
    assert_eq!(f.body[0].span.file, test_file());
}
