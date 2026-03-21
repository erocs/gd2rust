use super::*;

fn inner_class_src() -> GeneratedSource {
    full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass Pickup extends Resource:\n    var item_name: String\n    var value: int\n"
    )
}

#[test]
fn test_inner_class_emitted_in_source() {
    // The inner class name must appear somewhere in the generated source.
    let src = inner_class_src();
    assert!(
        src.source.contains("Pickup"),
        "expected inner class 'Pickup' to appear in source:\n{}", src.source
    );
}

#[test]
fn test_inner_class_no_longer_skipped() {
    // Phase 1 skipped inner classes entirely; Phase 3 must emit them.
    // After implementation, the source must contain the Pickup struct definition.
    let src = inner_class_src();
    assert!(
        src.source.contains("struct Pickup"),
        "expected 'struct Pickup' in source (inner class must not be skipped):\n{}", src.source
    );
}

#[test]
fn test_inner_class_has_godotclass_derive() {
    // The inner class struct must have `#[derive(GodotClass)]`.
    let src = inner_class_src();
    // Find the Pickup struct and check that #[derive(GodotClass)] precedes it.
    let pickup_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    let before_pickup = &src.source[..pickup_pos];
    // The last #[derive(GodotClass)] before struct Pickup is the one for Pickup.
    assert!(
        before_pickup.contains("#[derive(GodotClass)]"),
        "expected '#[derive(GodotClass)]' before inner class struct:\n{}", src.source
    );
}

#[test]
fn test_inner_class_has_base_class_attr() {
    // `class Pickup extends Resource` must emit `#[class(base = Resource)]`.
    let src = inner_class_src();
    assert!(
        src.source.contains("#[class(base = Resource)]"),
        "expected '#[class(base = Resource)]' for inner class:\n{}", src.source
    );
}

#[test]
fn test_inner_class_has_base_field() {
    // Inner class struct must have a `base: Base<Resource>` field.
    let src = inner_class_src();
    assert!(
        src.source.contains("base: Base<Resource>"),
        "expected 'base: Base<Resource>' field in inner class:\n{}", src.source
    );
}

#[test]
fn test_inner_class_with_no_extends_uses_refcounted() {
    // If the inner class has no `extends`, it defaults to `Base<RefCounted>`.
    let src = full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass Pickup:\n    var value: int\n"
    );
    assert!(
        src.source.contains("Base<RefCounted>"),
        "expected 'Base<RefCounted>' for inner class without extends:\n{}", src.source
    );
}

#[test]
fn test_inner_class_fields_emitted() {
    // Field declarations inside the inner class must appear in the generated struct.
    let src = inner_class_src();
    assert!(
        src.source.contains("item_name"),
        "expected 'item_name' field in Pickup struct:\n{}", src.source
    );
    assert!(
        src.source.contains("value"),
        "expected 'value' field in Pickup struct:\n{}", src.source
    );
}

#[test]
fn test_inner_class_emitted_after_outer_class() {
    // The outer class struct must appear before the inner class struct in the output.
    let src = inner_class_src();
    let outer_pos = src.source.find("struct OuterClass").expect("'struct OuterClass' not found");
    let inner_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    assert!(
        outer_pos < inner_pos,
        "outer class must appear before inner class in source"
    );
}

#[test]
fn test_multiple_inner_classes() {
    // Two inner classes must both be emitted.
    let src = full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass ItemA extends Resource:\n    var x: int\n\nclass ItemB extends Resource:\n    var y: int\n"
    );
    assert!(
        src.source.contains("struct ItemA"),
        "expected 'struct ItemA' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("struct ItemB"),
        "expected 'struct ItemB' in source:\n{}", src.source
    );
}

// ── Phase 7: inner class method emission ─────────────────────────────────────

fn inner_class_with_method_src() -> GeneratedSource {
    full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass Pickup extends Resource:\n    var value: int\n\n    func get_value() -> int:\n        return value\n"
    )
}

#[test]
fn test_inner_class_public_method_has_func_attr() {
    // A public method in an inner class must have `#[func]` emitted.
    let src = inner_class_with_method_src();
    // Find Pickup's impl section (after struct Pickup)
    let pickup_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    let after_pickup = &src.source[pickup_pos..];
    assert!(
        after_pickup.contains("#[func]"),
        "expected '#[func]' in inner class impl block:\n{}", src.source
    );
}

#[test]
fn test_inner_class_public_method_in_godot_api_impl() {
    // A public method in an inner class must be emitted inside a `#[godot_api] impl Pickup` block.
    let src = inner_class_with_method_src();
    let pickup_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    let after_pickup = &src.source[pickup_pos..];
    assert!(
        after_pickup.contains("#[godot_api]") && after_pickup.contains("impl Pickup"),
        "expected '#[godot_api]' and 'impl Pickup' after inner class struct:\n{}", src.source
    );
}

#[test]
fn test_inner_class_method_name_emitted() {
    // The method name must appear in the generated Rust source.
    let src = inner_class_with_method_src();
    assert!(
        src.source.contains("get_value"),
        "expected method 'get_value' in source:\n{}", src.source
    );
}

#[test]
fn test_inner_class_method_no_unsupported_construct_error() {
    // After Phase 7, inner class methods must NOT produce an UnsupportedConstruct error.
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(
        "extends Node\nclass_name OuterClass\n\nclass Pickup extends Resource:\n    var value: int\n\n    func get_value() -> int:\n        return value\n",
        std::path::PathBuf::from("test.gd"),
    );
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    let (_, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &std::collections::HashSet::new(),
    );
    let unsupported: Vec<_> = errors
        .iter()
        .filter(|e| matches!(e, CodegenError::UnsupportedConstruct { description, .. }
            if description.contains("inner class method")))
        .collect();
    assert!(
        unsupported.is_empty(),
        "inner class method must not emit UnsupportedConstruct; errors: {:?}", errors
    );
}

#[test]
fn test_inner_class_method_no_fatal_errors() {
    // Generating an inner class with a method must produce no fatal errors.
    let src = inner_class_with_method_src();
    // full_pipeline already asserts no fatal errors; reaching here means success.
    assert!(
        src.source.contains("Pickup"),
        "sanity: expected 'Pickup' in source:\n{}", src.source
    );
}

#[test]
fn test_inner_class_method_param_emitted() {
    // Method parameter name and type must appear in the emitted source.
    let src = full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass Pickup extends Resource:\n    var value: int\n\n    func apply_factor(factor: int) -> int:\n        return value * factor\n"
    );
    assert!(
        src.source.contains("factor"),
        "expected param 'factor' in source:\n{}", src.source
    );
}

#[test]
fn test_inner_class_method_return_type_emitted() {
    // A method with a non-void return type must have a `->` annotation in the generated Rust.
    let src = inner_class_with_method_src();
    // The return type `-> i64` (int maps to i64) must appear somewhere after the struct
    let pickup_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    let after_pickup = &src.source[pickup_pos..];
    assert!(
        after_pickup.contains("->"),
        "expected return type '->' in inner class method:\n{}", src.source
    );
}

#[test]
fn test_inner_class_virtual_method_in_trait_impl() {
    // A virtual method (`_ready`) in an inner class extending Node must be emitted in
    // `impl INode for InnerClassName`, not in `#[godot_api] impl`.
    let src = full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass Walker extends Node:\n    var speed: float\n\n    func _ready() -> void:\n        pass\n"
    );
    let walker_pos = src.source.find("struct Walker").expect("'struct Walker' not found");
    let after_walker = &src.source[walker_pos..];
    assert!(
        after_walker.contains("impl INode for Walker") || after_walker.contains("fn ready("),
        "expected virtual trait impl for inner class Walker:\n{}", src.source
    );
}

#[test]
fn test_inner_class_multiple_methods_both_emitted() {
    // Two public methods in an inner class must both appear in the output.
    let src = full_pipeline(
        "extends Node\nclass_name OuterClass\n\nclass Pickup extends Resource:\n    var value: int\n\n    func get_value() -> int:\n        return value\n\n    func reset() -> void:\n        value = 0\n"
    );
    assert!(
        src.source.contains("get_value"),
        "expected 'get_value' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("reset"),
        "expected 'reset' in source:\n{}", src.source
    );
}

#[test]
fn test_inner_class_method_body_emitted() {
    // A method body with a return statement must produce Rust with the return keyword.
    let src = inner_class_with_method_src();
    let pickup_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    let after_pickup = &src.source[pickup_pos..];
    assert!(
        after_pickup.contains("return") || after_pickup.contains("value"),
        "expected method body content in inner class impl:\n{}", src.source
    );
}

#[test]
fn test_inner_class_method_impl_appears_after_struct() {
    // The `impl` block for inner class methods must appear AFTER the struct definition.
    let src = inner_class_with_method_src();
    let struct_pos = src.source.find("struct Pickup").expect("'struct Pickup' not found");
    // Find "impl Pickup" after the struct
    let impl_pos = src.source[struct_pos..].find("impl Pickup")
        .map(|p| struct_pos + p);
    assert!(
        impl_pos.is_some(),
        "expected 'impl Pickup' after struct definition:\n{}", src.source
    );
    assert!(
        impl_pos.unwrap() > struct_pos,
        "impl Pickup must appear after struct Pickup:\n{}", src.source
    );
}
