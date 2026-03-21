use super::*;

// ── inner_class_method_tests.rs — Phase 7 ────────────────────────────────────
//
// Verifies that the TypeInferrer processes `Func` items inside InnerClass blocks:
//   - `inferred_return_type` is set on inner class functions
//   - params inside inner class functions have `inferred_type` set
//   - variable declarations in inner class method bodies are annotated
//   - no spurious errors when an inner class has no methods
//   - no errors when an inner class has methods
//   - multiple funcs in a single inner class are all processed
//
// Before Phase 7 the inferrer passed inner class items through unchanged
// (`Item::InnerClass(ic) => Item::InnerClass(ic)`), leaving all annotation
// slots as `None`. These tests will fail until `annotate_inner_class` runs a
// second pass over the inner class's `Item::Func` children.
// ─────────────────────────────────────────────────────────────────────────────

// ── Return type annotation ────────────────────────────────────────────────────

#[test]
fn test_inner_class_func_return_type_annotated() {
    // `func get_value() -> int:` inside an inner class must produce
    // `inferred_return_type = Some(InferredType::Int)`.
    let result = infer_str(
        "extends Node\nclass_name Outer\n\nclass Pickup extends Resource:\n    var value: int\n\n    func get_value() -> int:\n        return value\n"
    );
    let ic = result.file.items.iter()
        .find_map(|i| i.as_inner_class())
        .expect("expected InnerClass item");
    let func = ic.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func inside inner class");
    assert_eq!(
        func.inferred_return_type,
        Some(InferredType::Int),
        "inner class method must have inferred_return_type = Int; got {:?}", func.inferred_return_type
    );
}

#[test]
fn test_inner_class_void_func_return_type_annotated() {
    // `func reset() -> void:` must produce `inferred_return_type = Some(InferredType::Void)`.
    let result = infer_str(
        "extends Node\nclass_name Outer\n\nclass Pickup extends Resource:\n    var value: int\n\n    func reset() -> void:\n        pass\n"
    );
    let ic = result.file.items.iter()
        .find_map(|i| i.as_inner_class())
        .expect("expected InnerClass item");
    let func = ic.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func inside inner class");
    assert!(
        func.inferred_return_type.is_some(),
        "inner class void method must have inferred_return_type set; got None"
    );
}

// ── Parameter type annotation ─────────────────────────────────────────────────

#[test]
fn test_inner_class_func_param_type_annotated() {
    // `func scale(factor: int) -> int:` — the `factor` param must have
    // `inferred_type = Some(InferredType::Int)`.
    let result = infer_str(
        "extends Node\nclass_name Outer\n\nclass Pickup extends Resource:\n    var value: int\n\n    func scale(factor: int) -> int:\n        return value * factor\n"
    );
    let ic = result.file.items.iter()
        .find_map(|i| i.as_inner_class())
        .expect("expected InnerClass item");
    let func = ic.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func inside inner class");
    let param = func.params.first().expect("expected at least one param");
    assert_eq!(
        param.inferred_type,
        Some(InferredType::Int),
        "inner class method param must have inferred_type = Int; got {:?}", param.inferred_type
    );
}

// ── No errors for inner class with no methods ─────────────────────────────────

#[test]
fn test_inner_class_with_only_fields_no_error() {
    // An inner class containing only ClassVar items must produce no inference errors.
    let result = infer_str(
        "extends Node\nclass_name Outer\n\nclass Pickup extends Resource:\n    var item_name: String\n    var value: int\n"
    );
    assert!(
        no_errors(&result),
        "inner class with only fields must not produce errors: {:?}", result.diagnostics
    );
}

// ── No errors when inner class has methods ────────────────────────────────────

#[test]
fn test_inner_class_with_method_no_error() {
    // An inner class with a Func item must produce no inference errors after Phase 7.
    let result = infer_str(
        "extends Node\nclass_name Outer\n\nclass Pickup extends Resource:\n    var value: int\n\n    func get_value() -> int:\n        return value\n"
    );
    assert!(
        no_errors(&result),
        "inner class with method must not produce errors: {:?}", result.diagnostics
    );
}

// ── Multiple functions all annotated ─────────────────────────────────────────

#[test]
fn test_inner_class_multiple_funcs_all_annotated() {
    // Two funcs in an inner class must both have `inferred_return_type` set
    // (neither should remain `None`).
    let result = infer_str(
        "extends Node\nclass_name Outer\n\nclass Pickup extends Resource:\n    var value: int\n\n    func get_value() -> int:\n        return value\n\n    func reset() -> void:\n        pass\n"
    );
    let ic = result.file.items.iter()
        .find_map(|i| i.as_inner_class())
        .expect("expected InnerClass item");
    let funcs: Vec<_> = ic.items.iter().filter_map(|i| i.as_func()).collect();
    assert_eq!(funcs.len(), 2, "expected 2 funcs in inner class; found {}", funcs.len());
    for func in &funcs {
        assert!(
            func.inferred_return_type.is_some(),
            "inner class func '{}' must have inferred_return_type set; got None",
            func.name.value
        );
    }
}
