use super::*;

// ── cross_file_scan_tests.rs — Phase 11 ──────────────────────────────────────
//
// Verifies that `ClassRegistry::build()` with source files in `RegistryConfig`
// populates method and property entries from a full AST parse of the .gd files,
// not just the class_name/extends header scan.
//
// Before Phase 11, `scan_gd_file()` is a minimal header-only scanner:
// every UserDefined entry has `methods: vec![]` and `properties: vec![]`.
//
// Phase 11 adds `scan_gd_file_full()` and wires it as a second pass in
// `ClassRegistry::build()`.  After that, these tests become green.
//
// Fixture: `tests/fixtures/cross_file_user_class.gd`
//   class_name PlayerStats, extends Resource
//   methods: get_health() -> int, take_damage(amount: int) -> void,
//            is_alive() -> bool, reset(max_hp: int) -> void,
//            get_speed() -> float
//   properties: health: int, speed: float, player_name: String
// ─────────────────────────────────────────────────────────────────────────────

const FIXTURE: &str = "tests/fixtures/cross_file_user_class.gd";

// ── Class is registered ───────────────────────────────────────────────────────

#[test]
fn test_build_with_source_file_registers_class() {
    // The class must appear in the registry under its class_name.
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    let registry = ClassRegistry::build(config).expect("build should succeed");
    assert!(
        registry.is_known("PlayerStats"),
        "PlayerStats must be known after building with its source file"
    );
}

// ── Methods are populated after full scan ─────────────────────────────────────

#[test]
fn test_build_with_source_file_populates_methods() {
    // Before Phase 11: methods is empty.  After Phase 11: methods is non-empty.
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    let registry = ClassRegistry::build(config).expect("build should succeed");
    let entry = registry.get("PlayerStats").expect("PlayerStats must be in registry");
    assert!(
        !entry.methods.is_empty(),
        "PlayerStats must have methods populated after full scan; got 0 methods"
    );
}

#[test]
fn test_build_with_source_file_includes_get_health_method() {
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    let registry = ClassRegistry::build(config).expect("build should succeed");
    let entry = registry.get("PlayerStats").expect("PlayerStats must be in registry");
    assert!(
        entry.methods.iter().any(|m| m.name == "get_health"),
        "expected 'get_health' method in PlayerStats; found: {:?}",
        entry.methods.iter().map(|m| &m.name).collect::<Vec<_>>()
    );
}

#[test]
fn test_build_with_source_file_get_health_return_type_is_int() {
    // `func get_health() -> int:` must record return_type = InferredType::Int.
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    let registry = ClassRegistry::build(config).expect("build should succeed");
    let entry = registry.get("PlayerStats").expect("PlayerStats must be in registry");
    let method = entry.methods.iter()
        .find(|m| m.name == "get_health")
        .expect("expected 'get_health' method");
    assert_eq!(
        method.return_type,
        InferredType::Int,
        "get_health return type must be Int; got {:?}", method.return_type
    );
}

#[test]
fn test_build_with_source_file_take_damage_has_param() {
    // `func take_damage(amount: int) -> void:` must have one param named "amount".
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    let registry = ClassRegistry::build(config).expect("build should succeed");
    let entry = registry.get("PlayerStats").expect("PlayerStats must be in registry");
    let method = entry.methods.iter()
        .find(|m| m.name == "take_damage")
        .expect("expected 'take_damage' method");
    assert_eq!(
        method.params.len(), 1,
        "take_damage must have 1 param; got {}", method.params.len()
    );
    let param = &method.params[0];
    assert_eq!(
        param.name, "amount",
        "first param of take_damage must be 'amount'; got '{}'", param.name
    );
    assert_eq!(
        param.ty, InferredType::Int,
        "param 'amount' must be typed Int; got {:?}", param.ty
    );
}

#[test]
fn test_build_with_source_file_populates_properties() {
    // `var health: int` and `var speed: float` must appear as properties.
    let config = RegistryConfig::with_sources(vec![PathBuf::from(FIXTURE)]);
    let registry = ClassRegistry::build(config).expect("build should succeed");
    let entry = registry.get("PlayerStats").expect("PlayerStats must be in registry");
    assert!(
        !entry.properties.is_empty(),
        "PlayerStats must have properties populated after full scan; got 0 properties"
    );
    assert!(
        entry.properties.iter().any(|p| p.name == "health"),
        "expected property 'health' in PlayerStats; found: {:?}",
        entry.properties.iter().map(|p| &p.name).collect::<Vec<_>>()
    );
}
