use super::*;

#[test]
fn test_unknown_extends_emits_error() {
    let result = infer_str("extends UnknownBaseClass\n");
    assert!(has_error(&result));
}

#[test]
fn test_unknown_extends_produces_error_not_only_warning() {
    let result = infer_str("extends UnknownBaseClass\n");
    assert!(result.diagnostics.iter().any(|d| d.is_error()));
}

#[test]
fn test_known_extends_node_no_error() {
    let result = infer_str("extends Node\n");
    assert!(!has_error(&result));
}

#[test]
fn test_known_extends_node2d_no_error() {
    let result = infer_str("extends Node2D\n");
    assert!(!has_error(&result));
}

#[test]
fn test_known_extends_character_body_2d_no_error() {
    let result = infer_str("extends CharacterBody2D\n");
    assert!(!has_error(&result));
}
