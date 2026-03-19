use super::*;

#[test]
fn test_empty_file_gives_empty_result() {
    let result = infer_str("");
    assert!(result.file.items.is_empty());
    assert!(result.diagnostics.is_empty());
}

#[test]
fn test_infer_result_type_env_lookup() {
    let result = infer_str("var x: int\n");
    assert_eq!(result.type_env.lookup("x"), Some(&InferredType::Int));
}

#[test]
fn test_infer_result_file_has_items() {
    let result = infer_str("var x = 42\n");
    assert_eq!(result.file.items.len(), 1);
}

#[test]
fn test_infer_result_diagnostics_empty_on_clean_code() {
    let result = infer_str("var x: int = 1\n");
    assert!(result.diagnostics.is_empty());
}
