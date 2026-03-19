use super::*;

#[test]
fn test_static_var_int_uses_atomic_i64() {
    // `static var count: int` must emit `static COUNT: AtomicI64 = AtomicI64::new(0);`
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var count: int\n"
    );
    assert!(
        src.source.contains("AtomicI64"),
        "expected 'AtomicI64' for static int var:\n{}", src.source
    );
}

#[test]
fn test_static_var_bool_uses_atomic_bool() {
    // `static var flag: bool` must emit `static FLAG: AtomicBool = AtomicBool::new(false);`
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var flag: bool\n"
    );
    assert!(
        src.source.contains("AtomicBool"),
        "expected 'AtomicBool' for static bool var:\n{}", src.source
    );
}

#[test]
fn test_static_var_float_uses_mutex() {
    // `static var rate: float` must be wrapped in a Mutex since floats lack atomic primitives.
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var rate: float\n"
    );
    assert!(
        src.source.contains("Mutex"),
        "expected 'Mutex' for static float var:\n{}", src.source
    );
}

#[test]
fn test_static_var_not_in_struct_fields() {
    // The static var must NOT appear as a regular struct field inside the `{ }` block.
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var count: int\n"
    );
    // Find the struct definition and verify `count` is not a field.
    let struct_start = src.source.find("pub struct MyClass").expect("struct not found");
    let struct_end = src.source[struct_start..].find('}').unwrap_or(src.source.len()) + struct_start;
    let struct_body = &src.source[struct_start..struct_end];
    assert!(
        !struct_body.contains("count:"),
        "static var 'count' must not appear as a struct field:\n{struct_body}"
    );
}

#[test]
fn test_static_var_with_explicit_default_init() {
    // `static var n: int = 42` must emit `AtomicI64::new(42)`.
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var n: int = 42\n"
    );
    assert!(
        src.source.contains("AtomicI64::new(42)"),
        "expected 'AtomicI64::new(42)' for static int with explicit default:\n{}", src.source
    );
}

#[test]
fn test_static_var_name_uppercased() {
    // Static vars must be emitted with SCREAMING_SNAKE_CASE identifiers.
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var my_count: int\n"
    );
    assert!(
        src.source.contains("MY_COUNT"),
        "expected 'MY_COUNT' (SCREAMING_SNAKE_CASE) for static var 'my_count':\n{}", src.source
    );
}

#[test]
fn test_static_var_requires_atomic_import() {
    // AtomicI64 requires `use std::sync::atomic::{AtomicI64, Ordering};`
    let src = full_pipeline(
        "extends Node\nclass_name MyClass\nstatic var count: int\n"
    );
    let has_atomic_import = src.imports.iter().any(|i| i.contains("AtomicI64"))
        || src.source.contains("AtomicI64");
    assert!(
        has_atomic_import,
        "expected AtomicI64 import in generated code:\nimports: {:?}\nsource: {}", src.imports, src.source
    );
}
