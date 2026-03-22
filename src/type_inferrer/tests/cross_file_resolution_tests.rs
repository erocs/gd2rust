use super::*;
use std::path::PathBuf;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::lexer::lex;
use crate::parser::parse;
use crate::type_inferrer::infer;

// ── cross_file_resolution_tests.rs — Phase 11 ────────────────────────────────
//
// Verifies that when the ClassRegistry is built with a full scan of user .gd
// files (Phase 11 two-pass), the TypeInferrer can resolve method calls and
// property accesses on user-defined class instances with correct return types.
//
// Before Phase 11: user class entries have empty methods/properties, so any
// method call on a user-class receiver falls back to InferredType::Variant.
//
// After Phase 11: the registry knows `PlayerStats.get_health() -> int` and
// method call expressions on `PlayerStats` instances resolve to `Int`.
//
// Fixture used: `tests/fixtures/cross_file_user_class.gd`
//   class_name PlayerStats, methods: get_health()->int, take_damage(int)->void,
//   is_alive()->bool, get_speed()->float; properties: health:int, speed:float
// ─────────────────────────────────────────────────────────────────────────────

const FIXTURE: &str = "tests/fixtures/cross_file_user_class.gd";

/// Build a registry that includes the PlayerStats fixture with full method info.
fn registry_with_player_stats() -> ClassRegistry {
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    ClassRegistry::build(config).expect("build with PlayerStats fixture should succeed")
}

/// Infer types for `source` using the given registry (not just builtin_only).
fn infer_with(source: &str, registry: &ClassRegistry) -> InferResult {
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    infer(file, registry)
}

// ── Baseline: user class is resolvable ────────────────────────────────────────

#[test]
fn test_user_class_known_in_registry_no_error() {
    // Referencing a local var typed as PlayerStats must not produce errors.
    let registry = registry_with_player_stats();
    let result = infer_with(
        "extends Node\nfunc f(ps: PlayerStats) -> void:\n    pass\n",
        &registry,
    );
    assert!(
        no_errors(&result),
        "using a user-class param must not produce errors: {:?}", result.diagnostics
    );
}

// ── Method call returns correct type after full scan ──────────────────────────

#[test]
fn test_method_call_on_user_class_resolves_return_type() {
    // `ps.get_health()` on a PlayerStats param must resolve to Int after full scan.
    // Before Phase 11 (no full scan): resolves to Variant.
    let registry = registry_with_player_stats();
    let result = infer_with(
        "extends Node\nfunc f(ps: PlayerStats) -> void:\n    var hp = ps.get_health()\n",
        &registry,
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    // Find `var hp = ps.get_health()` VarDecl in the func body
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let vd = func.body.iter()
        .find_map(|s| {
            if let crate::ast::StmtKind::VarDecl(v) = &s.kind { Some(v) } else { None }
        })
        .expect("expected VarDecl for 'hp'");
    assert_eq!(
        vd.inferred_type,
        Some(InferredType::Int),
        "ps.get_health() must resolve to Int after full scan; got {:?}", vd.inferred_type
    );
}

#[test]
fn test_bool_method_on_user_class_resolves() {
    // `ps.is_alive()` must resolve to Bool.
    let registry = registry_with_player_stats();
    let result = infer_with(
        "extends Node\nfunc f(ps: PlayerStats) -> void:\n    var alive = ps.is_alive()\n",
        &registry,
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let vd = func.body.iter()
        .find_map(|s| {
            if let crate::ast::StmtKind::VarDecl(v) = &s.kind { Some(v) } else { None }
        })
        .expect("expected VarDecl for 'alive'");
    assert_eq!(
        vd.inferred_type,
        Some(InferredType::Bool),
        "ps.is_alive() must resolve to Bool; got {:?}", vd.inferred_type
    );
}

// ── Property access resolves to correct type ──────────────────────────────────

#[test]
fn test_property_access_on_user_class_resolves_type() {
    // `ps.health` on a PlayerStats must resolve to Int after full scan.
    let registry = registry_with_player_stats();
    let result = infer_with(
        "extends Node\nfunc f(ps: PlayerStats) -> void:\n    var h = ps.health\n",
        &registry,
    );
    assert!(no_errors(&result), "unexpected errors: {:?}", result.diagnostics);
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let vd = func.body.iter()
        .find_map(|s| {
            if let crate::ast::StmtKind::VarDecl(v) = &s.kind { Some(v) } else { None }
        })
        .expect("expected VarDecl for 'h'");
    assert_eq!(
        vd.inferred_type,
        Some(InferredType::Int),
        "ps.health must resolve to Int; got {:?}", vd.inferred_type
    );
}

// ── Without full scan, method call falls back to Variant ─────────────────────

#[test]
fn test_user_class_method_without_full_scan_falls_back_to_variant() {
    // Using builtin_only registry (no PlayerStats methods), the call must not
    // resolve to Int — it should be Variant or absent, confirming the full-scan
    // upgrade is what gives correctness.
    // (Note: this test may produce an error or Variant depending on registry state.)
    let registry = ClassRegistry::build(RegistryConfig::builtin_only())
        .expect("builtin_only should build");
    let result = infer_with(
        "extends Node\nfunc f(ps: PlayerStats) -> void:\n    var hp = ps.get_health()\n",
        &registry,
    );
    // With no full scan, inferred type must NOT be Int — it should be Variant.
    let func = result.file.items.iter()
        .find_map(|i| i.as_func())
        .expect("expected Func item");
    let vd = func.body.iter()
        .find_map(|s| {
            if let crate::ast::StmtKind::VarDecl(v) = &s.kind { Some(v) } else { None }
        })
        .expect("expected VarDecl for 'hp'");
    assert_ne!(
        vd.inferred_type,
        Some(InferredType::Int),
        "without full scan, ps.get_health() must NOT resolve to Int; it should fall back"
    );
}
