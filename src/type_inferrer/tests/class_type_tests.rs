use super::*;

#[test]
fn test_known_class_node() {
    let result = infer_str("var node: Node\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_known_class_node2d() {
    let result = infer_str("var sprite: Node2D\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node2D".to_string())));
}

#[test]
fn test_known_class_no_diagnostics() {
    let result = infer_str("var node: Node\n");
    assert!(no_errors(&result));
}

#[test]
fn test_unknown_class_falls_back_to_variant() {
    let result = infer_str("var x: SomeUnknownClass\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Variant));
}

#[test]
fn test_unknown_class_emits_warning() {
    let result = infer_str("var x: SomeUnknownClass\n");
    assert!(has_warning(&result));
}

#[test]
fn test_unknown_class_not_error() {
    // Contract: unresolvable types → Warning, not Error
    let result = infer_str("var x: SomeUnknownClass\n");
    assert!(!has_error(&result));
}

#[test]
fn test_unknown_class_warning_mentions_name() {
    let result = infer_str("var x: DefinitelyMissingClass\n");
    let msgs: Vec<&str> = result.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert!(
        msgs.iter().any(|m| m.contains("DefinitelyMissingClass")),
        "expected a diagnostic message containing \"DefinitelyMissingClass\", got: {:?}",
        msgs
    );
}

#[test]
fn test_multiple_unknown_classes_multiple_warnings() {
    let result = infer_str("var a: MissingA\nvar b: MissingB\n");
    let warnings: Vec<_> = result.diagnostics.iter().filter(|d| d.is_warning()).collect();
    assert!(warnings.len() >= 2);
}
