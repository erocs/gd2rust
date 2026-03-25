use super::*;

fn input() -> InferredType {
    InferredType::Class("Input".into())
}

#[test]
fn test_is_action_pressed_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &input(),
        "is_action_pressed",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_is_action_pressed_expression_contains_singleton() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "is_action_pressed",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_is_action_pressed_expression_contains_method() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "is_action_pressed",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("is_action_pressed"),
        "expected 'is_action_pressed' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_is_action_just_pressed_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &input(),
        "is_action_just_pressed",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_is_action_just_pressed_expression_contains_singleton_and_method() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "is_action_just_pressed",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("is_action_just_pressed"),
        "expected 'is_action_just_pressed' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_is_action_just_released_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &input(),
        "is_action_just_released",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_is_action_just_released_expression_contains_singleton_and_method() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "is_action_just_released",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("is_action_just_released"),
        "expected 'is_action_just_released' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_axis_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &input(),
        "get_axis",
        &[InferredType::GdString, InferredType::GdString],
    ).is_some());
}

#[test]
fn test_get_axis_expression_contains_singleton_and_method() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "get_axis",
        &[InferredType::GdString, InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("get_axis"),
        "expected 'get_axis' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_vector_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &input(),
        "get_vector",
        &[
            InferredType::GdString,
            InferredType::GdString,
            InferredType::GdString,
            InferredType::GdString,
        ],
    ).is_some());
}

#[test]
fn test_get_vector_expression_contains_singleton_and_method() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "get_vector",
        &[
            InferredType::GdString,
            InferredType::GdString,
            InferredType::GdString,
            InferredType::GdString,
        ],
    ).unwrap();
    assert!(
        result.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("get_vector"),
        "expected 'get_vector' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_action_strength_returns_some() {
    assert!(RustGdextApiMap.map_method_call(
        &input(),
        "get_action_strength",
        &[InferredType::GdString],
    ).is_some());
}

#[test]
fn test_get_action_strength_expression_contains_singleton_and_method() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "get_action_strength",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        result.expression.contains("Input::singleton()"),
        "expected 'Input::singleton()' in:\n{:?}",
        result.expression
    );
    assert!(
        result.expression.contains("get_action_strength"),
        "expected 'get_action_strength' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_is_action_pressed_expression_no_into() {
    // AsArg<StringName> handles coercion — no .into() needed
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "is_action_pressed",
        &[InferredType::GdString],
    ).unwrap();
    assert!(
        !result.expression.contains(".into()"),
        "expected no '.into()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_axis_expression_no_into() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "get_axis",
        &[InferredType::GdString, InferredType::GdString],
    ).unwrap();
    assert!(
        !result.expression.contains(".into()"),
        "expected no '.into()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_get_vector_expression_no_into() {
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "get_vector",
        &[
            InferredType::GdString,
            InferredType::GdString,
            InferredType::GdString,
            InferredType::GdString,
        ],
    ).unwrap();
    assert!(
        !result.expression.contains(".into()"),
        "expected no '.into()' in:\n{:?}",
        result.expression
    );
}

#[test]
fn test_input_receiver_unknown_singleton_method_falls_through_to_node_method() {
    // Class("Input") + a node self-method → fallthrough, returns Some
    let result = RustGdextApiMap.map_method_call(
        &input(),
        "queue_free",
        &[],
    );
    assert!(result.is_some(), "queue_free on Input receiver should fall through to node self-method");
    assert!(result.unwrap().expression.contains("self.base_mut()"));
}

#[test]
fn test_input_singleton_methods_have_no_imports() {
    let methods: &[(&str, &[InferredType])] = &[
        ("is_action_pressed",      &[InferredType::GdString]),
        ("is_action_just_pressed", &[InferredType::GdString]),
        ("is_action_just_released",&[InferredType::GdString]),
        ("get_action_strength",    &[InferredType::GdString]),
    ];
    for (method, args) in methods {
        let result = RustGdextApiMap
            .map_method_call(&input(), method, args)
            .unwrap_or_else(|| panic!("{method} should return Some"));
        assert!(result.required_imports.is_empty(), "{method} should have no imports");
    }
}
