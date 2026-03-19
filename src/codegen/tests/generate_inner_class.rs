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
