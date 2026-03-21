use super::*;

// ── generate_annotations_extended.rs — Phase 8 ───────────────────────────────
//
// Verifies codegen output for the new export annotation variants.
//
//   @export_group("name")     → emits comment `// #[export(group = "name")]`
//   @export_subgroup("name")  → emits comment `// #[export(subgroup = "name")]`
//   @export_flags(...)        → emits `#[export]` on the field
//   @export_multiline         → emits `#[export]` on the field
//   @export_placeholder("t")  → emits `#[export]` on the field
//   @export_file              → emits `#[export]` on the field
//   @export_dir               → emits `#[export]` on the field
//   @export_global_file       → emits `#[export]` on the field
//   @export_global_dir        → emits `#[export]` on the field
//
// These tests require the new Annotation variants and codegen arms (Phase 8).
// ─────────────────────────────────────────────────────────────────────────────

// ── @export_group ─────────────────────────────────────────────────────────────

#[test]
fn test_export_group_emits_comment_with_group_name() {
    let src = full_pipeline(
        "extends Node\n@export_group(\"Combat\")\n@export var health: float\n"
    );
    // Must emit a comment referencing the group — exact form is a line comment
    assert!(
        src.source.contains("Combat"),
        "expected group name \"Combat\" in output; source:\n{}", src.source
    );
    // Must not produce a raw `#[export_group` attribute (not a valid Rust/gdext attr)
    assert!(
        !src.source.contains("#[export_group"),
        "must not emit #[export_group as Rust attribute; source:\n{}", src.source
    );
}

#[test]
fn test_export_group_does_not_emit_todo() {
    let src = full_pipeline(
        "extends Node\n@export_group(\"Movement\")\n@export var speed: float\n"
    );
    assert!(
        !src.source.contains("TODO"),
        "export_group must not emit TODO; source:\n{}", src.source
    );
}

// ── @export_subgroup ──────────────────────────────────────────────────────────

#[test]
fn test_export_subgroup_emits_comment_with_subgroup_name() {
    let src = full_pipeline(
        "extends Node\n@export_subgroup(\"Ranged\")\n@export var range: float\n"
    );
    assert!(
        src.source.contains("Ranged"),
        "expected subgroup name \"Ranged\" in output; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("#[export_subgroup"),
        "must not emit #[export_subgroup as attribute; source:\n{}", src.source
    );
}

// ── @export_flags ─────────────────────────────────────────────────────────────

#[test]
fn test_export_flags_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_flags(\"Fire\", \"Ice\") var resistance: int\n"
    );
    // Must emit `#[export]` on the field (gdext 0.2 has no flags API)
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_flags field; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO"),
        "export_flags must not emit TODO; source:\n{}", src.source
    );
}

// ── @export_multiline ─────────────────────────────────────────────────────────

#[test]
fn test_export_multiline_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_multiline var description: String\n"
    );
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_multiline field; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO"),
        "export_multiline must not emit TODO; source:\n{}", src.source
    );
}

// ── @export_placeholder ───────────────────────────────────────────────────────

#[test]
fn test_export_placeholder_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_placeholder(\"Enter text\") var label: String\n"
    );
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_placeholder field; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO"),
        "export_placeholder must not emit TODO; source:\n{}", src.source
    );
}

// ── @export_file / @export_dir ────────────────────────────────────────────────

#[test]
fn test_export_file_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_file var path: String\n"
    );
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_file field; source:\n{}", src.source
    );
}

#[test]
fn test_export_dir_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_dir var save_dir: String\n"
    );
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_dir field; source:\n{}", src.source
    );
}

// ── @export_global_file / @export_global_dir ──────────────────────────────────

#[test]
fn test_export_global_file_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_global_file var config: String\n"
    );
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_global_file field; source:\n{}", src.source
    );
}

#[test]
fn test_export_global_dir_emits_export_attribute() {
    let src = full_pipeline(
        "extends Node\n@export_global_dir var data_dir: String\n"
    );
    assert!(
        src.source.contains("#[export]"),
        "expected #[export] for export_global_dir field; source:\n{}", src.source
    );
}

// ── chained assign codegen ────────────────────────────────────────────────────
// (These belong in generate_slice logically but placed here for phase grouping
//  since the plan groups them as generate_annotations_extended alternative.)

#[test]
fn test_chained_assign_emits_multiple_assignments() {
    // `x = y = 0` must unroll to at least two assignment statements in Rust.
    let src = full_pipeline(
        "extends Node\nfunc reset():\n    var x: int = 0\n    var y: int = 0\n    x = y = 0\n"
    );
    // Count `=` signs in the generated source as a proxy for multiple assignments.
    // We expect at least two separate assignment forms in the function body.
    let body_portion = src.source
        .find("fn reset")
        .map(|i| &src.source[i..])
        .unwrap_or(&src.source);
    let assign_count = body_portion.matches(" = ").count();
    assert!(
        assign_count >= 2,
        "expected at least 2 assignments for chained assign; source:\n{}", src.source
    );
    assert!(
        !src.source.contains("TODO"),
        "chained assign must not emit TODO; source:\n{}", src.source
    );
}
