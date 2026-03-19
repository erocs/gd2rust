use super::*;

#[test]
fn test_connect_method_mapped_for_node() {
    // `connect("signal_name", callable)` must have an ApiMap entry for Node subclasses.
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Node".into()),
        "connect",
        &[InferredType::GdString, InferredType::Callable],
    );
    assert!(
        result.is_some(),
        "expected 'connect' to be mapped for a Node receiver"
    );
}

#[test]
fn test_disconnect_method_mapped_for_node() {
    // `disconnect("signal_name", callable)` must have an ApiMap entry for Node subclasses.
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Node".into()),
        "disconnect",
        &[InferredType::GdString, InferredType::Callable],
    );
    assert!(
        result.is_some(),
        "expected 'disconnect' to be mapped for a Node receiver"
    );
}

#[test]
fn test_emit_signal_with_args_adds_to_variant_wrapping() {
    // The emit_signal mapping must include `.to_variant()` for each data argument
    // (args 1..N — arg 0 is the signal name which uses `.into()`).
    let result = RustGdextApiMap.map_method_call(
        &InferredType::Class("Node".into()),
        "emit_signal",
        &[InferredType::GdString, InferredType::Int],
    ).expect("emit_signal must be mapped for Node");
    assert!(
        result.expression.contains("to_variant()"),
        "expected 'to_variant()' in emit_signal mapping expression; got: {:?}",
        result.expression
    );
}
