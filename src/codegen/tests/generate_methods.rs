use super::*;

#[test]
fn test_virtual_method_emitted_in_trait_impl_block() {
    let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
    assert!(
        src.source.contains("impl INode2D for"),
        "expected 'impl INode2D for' in source:\n{}", src.source
    );
}

#[test]
fn test_virtual_ready_has_fn_ready_not_fn_underscore_ready() {
    // In gdext, _ready() maps to fn ready() in the virtual trait impl
    let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' in source:\n{}", src.source
    );
}

#[test]
fn test_virtual_method_not_in_godot_api_impl_block() {
    let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
    // virtual methods must NOT appear under #[func] in the godot_api impl
    assert!(
        !src.source.contains("#[func]\n    pub fn ready"),
        "expected '#[func]\\n    pub fn ready' to be absent from source:\n{}", src.source
    );
    assert!(
        !src.source.contains("#[func]\npub fn ready"),
        "expected '#[func]\\npub fn ready' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_public_method_in_api_impl_with_func_attribute() {
    let src = full_pipeline(
        "extends Node\nfunc take_damage(amount: int) -> void:\n    pass\n"
    );
    assert!(
        src.source.contains("#[func]"),
        "expected '#[func]' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("pub fn take_damage"),
        "expected 'pub fn take_damage' in source:\n{}", src.source
    );
}

#[test]
fn test_public_method_param_typed_correctly() {
    let src = full_pipeline(
        "extends Node\nfunc take_damage(amount: int) -> void:\n    pass\n"
    );
    assert!(
        src.source.contains("amount: i64"),
        "expected 'amount: i64' in source:\n{}", src.source
    );
}

#[test]
fn test_private_non_virtual_method_in_plain_impl() {
    // _my_helper does not match any virtual method in Node — should be a plain impl fn
    let src = full_pipeline("extends Node\nfunc _my_helper():\n    pass\n");
    // plain impl method: no #[func], no virtual trait impl
    assert!(
        !src.source.contains("#[func]"),
        "expected '#[func]' to be absent from source:\n{}", src.source
    );
    assert!(
        !src.source.contains("impl INode for"),
        "expected 'impl INode for' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_void_return_omits_arrow() {
    let src = full_pipeline(
        "extends Node\nfunc do_thing() -> void:\n    pass\n"
    );
    assert!(
        !src.source.contains("->"),
        "expected '->' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_non_void_return_has_arrow_and_type() {
    let src = full_pipeline(
        "extends Node\nfunc get_health() -> int:\n    return 100\n"
    );
    assert!(
        src.source.contains("->"),
        "expected '->' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("i64"),
        "expected 'i64' in source:\n{}", src.source
    );
}

#[test]
fn test_coroutine_function_gets_coroutine_attribute() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n"
    );
    assert!(
        src.source.contains("#[coroutine]"),
        "expected '#[coroutine]' in source:\n{}", src.source
    );
}

#[test]
fn test_non_coroutine_function_has_no_coroutine_attribute() {
    let src = full_pipeline(
        "extends Node\nfunc regular():\n    pass\n"
    );
    assert!(
        !src.source.contains("#[coroutine]"),
        "expected '#[coroutine]' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_multiple_methods_all_emitted() {
    let src = full_pipeline(
        "extends Node\nfunc foo():\n    pass\nfunc bar():\n    pass\n"
    );
    assert!(
        src.source.contains("fn foo("),
        "expected 'fn foo(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("fn bar("),
        "expected 'fn bar(' in source:\n{}", src.source
    );
}

#[test]
fn test_static_method_emitted() {
    let src = full_pipeline(
        "extends Node\nstatic func create() -> Node:\n    return Node.new()\n"
    );
    assert!(
        src.source.contains("fn create("),
        "expected 'fn create(' in source:\n{}", src.source
    );
}

#[test]
fn test_static_method_has_no_self_param() {
    // static func maps to an associated function — no &self or &mut self
    let src = full_pipeline(
        "extends Node\nstatic func create() -> Node:\n    return Node.new()\n"
    );
    // The signature must not contain self as a parameter
    // Find the fn create( ... ) signature and verify no self before closing )
    let fn_pos = src.source.find("fn create(").expect("fn create not found");
    let paren_end = src.source[fn_pos..].find(')').expect("closing ) not found");
    let params = &src.source[fn_pos..fn_pos + paren_end];
    assert!(!params.contains("self"), "static func must not have self param; got: {params}");
}

#[test]
fn test_combined_virtual_public_private_methods() {
    // All three routing types in one class — verifies ordering / impl-block correctness
    let src = full_pipeline(
        "extends Node2D\n\
         func _ready():\n    pass\n\
         func take_damage(amount: int) -> void:\n    pass\n\
         func _my_helper():\n    pass\n"
    );
    // Virtual _ready → impl INode2D for
    assert!(src.source.contains("impl INode2D for"), "virtual impl block missing");
    assert!(src.source.contains("fn ready("), "fn ready missing");
    // Public take_damage → #[func] pub fn
    assert!(src.source.contains("#[func]"), "#[func] missing");
    assert!(src.source.contains("pub fn take_damage"), "take_damage missing");
    // Private helper → plain fn, no #[func], no virtual trait
    assert!(src.source.contains("fn _my_helper(") || src.source.contains("fn my_helper("),
        "private helper fn missing");
}

// ── Phase 5 tests: super calls ─────────────────────────────────────────────────

#[test]
fn test_super_call_emits_base_mut() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    super._ready()\n"
    );
    assert!(
        src.source.contains("self.base_mut()"),
        "expected 'self.base_mut()' in source:\n{}", src.source
    );
}

#[test]
fn test_super_call_does_not_emit_literal_super() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    super._ready()\n"
    );
    // Should not emit 'super._ready()' verbatim
    assert!(
        !src.source.contains("super._ready"),
        "expected no 'super._ready' in source:\n{}", src.source
    );
}

#[test]
fn test_super_call_emits_method_name() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    super._ready()\n"
    );
    assert!(
        src.source.contains("ready()"),
        "expected '_ready' method name in super call in source:\n{}", src.source
    );
}

// ── Phase 3 tests ─────────────────────────────────────────────────────────────

#[test]
fn test_virtual_method_no_func_attribute() {
    // Virtual methods live in `impl ITrait for Struct` — they must NOT have
    // `#[func]`.  The existing `test_virtual_method_not_in_godot_api_impl_block`
    // only checks for `#[func]\n    pub fn ready` (with `pub`) but codegen emits
    // `fn ready` (no `pub`), so that test does not catch the bug.
    // This test specifically checks for `#[func]\n    fn ready(` (no pub).
    let src = full_pipeline("extends Node2D\nfunc _ready():\n    pass\n");
    assert!(
        !src.source.contains("#[func]\n    fn ready("),
        "virtual method must not have #[func]; got:\n{}", src.source
    );
}
