use super::*;

#[test]
fn test_add_child_on_node_receiver_returns_some() {
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Node2D".into()),
        "add_child",
        &[InferredType::Class("Node".into())],
    );
    assert!(result.is_some(), "ApiMap must handle add_child on a Node receiver");
}

#[test]
fn test_emit_signal_on_node_receiver_returns_some() {
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Node2D".into()),
        "emit_signal",
        &[InferredType::GdString, InferredType::Variant],
    );
    assert!(result.is_some(), "ApiMap must handle emit_signal on a Node receiver");
}

#[test]
fn test_input_is_action_pressed_returns_some() {
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Input".into()),
        "is_action_pressed",
        &[InferredType::GdString],
    );
    assert!(result.is_some(), "ApiMap must handle Input.is_action_pressed");
}

#[test]
fn test_input_get_axis_returns_some() {
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Input".into()),
        "get_axis",
        &[InferredType::GdString, InferredType::GdString],
    );
    assert!(result.is_some(), "ApiMap must handle Input.get_axis");
}

/// Problem 1 discriminating test: a clearly non-Node user class must NOT be
/// routed to node self-methods.  Decides the ClassRegistry-injection vs
/// heuristic design question; implementation must return `None` here.
#[test]
fn test_non_node_class_receiver_does_not_map_node_method() {
    // Resource is a built-in Godot class that is NOT a Node subclass.
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Resource".into()),
        "queue_free",
        &[],
    );
    assert!(
        result.is_none(),
        "ApiMap must not route queue_free to a Resource (non-Node) receiver",
    );
}
