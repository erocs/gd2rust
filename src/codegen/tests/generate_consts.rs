use super::*;

#[test]
fn test_const_declaration_emitted() {
    let src = full_pipeline("extends Node\nconst MAX_HEALTH = 100\n");
    assert!(
        src.source.contains("MAX_HEALTH"),
        "expected 'MAX_HEALTH' in source:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Class constants: must be emitted at module level, not inside impl blocks.
//
// Real-world issue (enemy.gd): `const WALK_SPEED = 22.0` was emitted inside
// `impl Enemy { … }` as an associated constant.  Methods inside
// `impl ICharacterBody2D for Enemy { … }` (a *separate* impl block) then
// referenced it as bare `WALK_SPEED`, which is not in scope there.
//
// Rust resolves associated constants only via `Self::CONST` or `Type::CONST`.
// Module-level constants are in scope everywhere in the file, so emitting
// them at module level (outside all impl blocks) is the correct fix.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_class_const_emitted_at_module_level_not_inside_impl() {
    // A GDScript class constant must become a module-level Rust constant so it
    // is accessible from all impl blocks (trait impl and inherent impl alike).
    let src = full_pipeline("extends Node\nclass_name Enemy\nconst WALK_SPEED = 22.0\n");
    assert!(
        src.source.contains("WALK_SPEED"),
        "WALK_SPEED constant must appear in source:\n{}", src.source
    );
    let const_idx = src.source.find("WALK_SPEED")
        .expect("WALK_SPEED must appear in source");
    // The first `impl ` marks the start of the impl blocks section.
    let first_impl_idx = src.source.find("\nimpl ").unwrap_or(usize::MAX);
    assert!(
        const_idx < first_impl_idx,
        "WALK_SPEED must appear before the first impl block (i.e. at module level):\n{}", src.source
    );
}

#[test]
fn test_class_const_float_emitted_at_module_level() {
    let src = full_pipeline("extends CharacterBody2D\nclass_name Enemy\nconst WALK_SPEED = 22.0\n");
    let const_idx = src.source.find("WALK_SPEED").expect("WALK_SPEED not in source");
    let first_impl_idx = src.source.find("\nimpl ").unwrap_or(usize::MAX);
    assert!(
        const_idx < first_impl_idx,
        "float constant must be module-level:\n{}", src.source
    );
}

#[test]
fn test_class_const_accessible_by_bare_name_in_virtual_method() {
    // A class constant used inside a virtual method body (_physics_process) must
    // compile without `Self::` qualification.  This requires the constant to be
    // at module level so the bare name is in scope in the trait impl block.
    let src = full_pipeline(
        "extends CharacterBody2D\nclass_name Enemy\nconst WALK_SPEED = 22.0\nfunc _physics_process(delta):\n    var v = WALK_SPEED\n"
    );
    assert!(
        src.source.contains("WALK_SPEED"),
        "WALK_SPEED must appear in the method body:\n{}", src.source
    );
    // Verify that the constant appears in scope: either at module level (before
    // any impl) so bare `WALK_SPEED` compiles, or as `Self::WALK_SPEED`.
    let uses_self_prefix = src.source.contains("Self::WALK_SPEED");
    let const_idx = src.source.find("const WALK_SPEED").unwrap_or(usize::MAX);
    let first_impl_idx = src.source.find("\nimpl ").unwrap_or(usize::MAX);
    let is_module_level = const_idx < first_impl_idx;
    assert!(
        uses_self_prefix || is_module_level,
        "WALK_SPEED must be reachable in virtual method body (module-level const or Self::); got:\n{}", src.source
    );
}

#[test]
fn test_multiple_class_consts_all_at_module_level() {
    let src = full_pipeline(
        "extends Node\nclass_name Enemy\nconst WALK_SPEED = 22.0\nconst JUMP_FORCE = 300.0\n"
    );
    let first_impl_idx = src.source.find("\nimpl ").unwrap_or(usize::MAX);
    let walk_idx = src.source.find("WALK_SPEED").expect("WALK_SPEED not in source");
    let jump_idx = src.source.find("JUMP_FORCE").expect("JUMP_FORCE not in source");
    assert!(
        walk_idx < first_impl_idx,
        "WALK_SPEED must be before first impl block:\n{}", src.source
    );
    assert!(
        jump_idx < first_impl_idx,
        "JUMP_FORCE must be before first impl block:\n{}", src.source
    );
}
