use super::*;
use std::io::Write as IoWrite;

// Phase 16: Supplemental extension_apis loading tests.
// RegistryConfig::extension_apis paths are loaded by build() after the builtin
// DB and merged with or_insert — builtin entries always win.

// ── helpers ───────────────────────────────────────────────────────────────────

/// Minimal valid extension_api JSON with a single custom class `name` that
/// extends `Node`. Optionally includes a method named `method_name`.
fn supplemental_json(class_name: &str, method_name: Option<&str>) -> String {
    let methods = if let Some(m) = method_name {
        format!(
            r#"[{{"name":"{m}","is_virtual":false,"is_required":false,"is_static":false,"arguments":[],"return_value":{{"type":"void"}}}}]"#
        )
    } else {
        "[]".to_string()
    };
    format!(
        r#"{{"header":{{"version_major":4,"version_minor":6,"version_patch":1}},"singletons":[],"classes":[{{"name":"{class_name}","inherits":"Node","methods":{methods},"properties":[],"signals":[]}}]}}"#
    )
}

/// Write a string to a temp file and return its path.
fn write_temp_json(name: &str, content: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("gd2rust_test_{name}.json"));
    let mut f = std::fs::File::create(&path).expect("failed to create temp file");
    f.write_all(content.as_bytes()).expect("failed to write temp file");
    path
}

// ── valid supplemental adds new class ─────────────────────────────────────────

#[test]
fn test_supplemental_valid_json_adds_new_class() {
    let json = supplemental_json("MyPlugin", None);
    let path = write_temp_json("supplemental_adds_class", &json);
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path],
        source_files: vec![],
    };
    let registry = ClassRegistry::build(config).unwrap();
    assert!(registry.is_known("MyPlugin"), "MyPlugin from supplemental should be known");
}

#[test]
fn test_supplemental_class_appears_in_class_names() {
    let json = supplemental_json("SupplementalNode", None);
    let path = write_temp_json("supplemental_class_names", &json);
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path],
        source_files: vec![],
    };
    let registry = ClassRegistry::build(config).unwrap();
    let names: Vec<&str> = registry.class_names().collect();
    assert!(
        names.contains(&"SupplementalNode"),
        "SupplementalNode should appear in class_names()"
    );
}

// ── builtin class not overwritten by supplemental ─────────────────────────────

#[test]
fn test_builtin_class_not_overwritten_by_supplemental() {
    // A supplemental with a class named "Node" must NOT overwrite the builtin Node
    let json = format!(
        r#"{{"header":{{"version_major":4,"version_minor":6,"version_patch":1}},"singletons":[],"classes":[{{"name":"Node","inherits":null,"methods":[{{"name":"fake_method","is_virtual":false,"is_required":false,"is_static":false,"arguments":[],"return_value":{{"type":"void"}}}}],"properties":[],"signals":[]}}]}}"#
    );
    let path = write_temp_json("supplemental_no_overwrite", &json);
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path],
        source_files: vec![],
    };
    let registry = ClassRegistry::build(config).unwrap();
    // The builtin Node should NOT have fake_method
    let node = registry.get("Node").expect("Node must exist");
    assert!(
        node.methods.iter().all(|m| m.name != "fake_method"),
        "builtin Node should not be overwritten with supplemental fake_method"
    );
}

// ── supplemental class accessible via resolve_method() ───────────────────────

#[test]
fn test_supplemental_class_method_resolvable() {
    let json = supplemental_json("MyPlugin", Some("do_something"));
    let path = write_temp_json("supplemental_resolve_method", &json);
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path],
        source_files: vec![],
    };
    let registry = ClassRegistry::build(config).unwrap();
    let method = registry.resolve_method("MyPlugin", "do_something");
    assert!(method.is_some(), "do_something should be resolvable on MyPlugin");
}

// ── multiple supplemental files ───────────────────────────────────────────────

#[test]
fn test_multiple_supplemental_files_both_merged() {
    let json_a = supplemental_json("PluginA", None);
    let json_b = supplemental_json("PluginB", None);
    let path_a = write_temp_json("multi_supplemental_a", &json_a);
    let path_b = write_temp_json("multi_supplemental_b", &json_b);
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path_a, path_b],
        source_files: vec![],
    };
    let registry = ClassRegistry::build(config).unwrap();
    assert!(registry.is_known("PluginA"), "PluginA from first supplemental should be known");
    assert!(registry.is_known("PluginB"), "PluginB from second supplemental should be known");
}

#[test]
fn test_supplemental_duplicate_class_first_wins() {
    // Two supplemental files both define "DupClass" — the first one's data wins
    let json_first = supplemental_json("DupClass", Some("first_method"));
    let json_second = format!(
        r#"{{"header":{{"version_major":4,"version_minor":6,"version_patch":1}},"singletons":[],"classes":[{{"name":"DupClass","inherits":"Node","methods":[{{"name":"second_method","is_virtual":false,"is_required":false,"is_static":false,"arguments":[],"return_value":{{"type":"void"}}}}],"properties":[],"signals":[]}}]}}"#
    );
    let path_first = write_temp_json("dup_class_first", &json_first);
    let path_second = write_temp_json("dup_class_second", &json_second);
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path_first, path_second],
        source_files: vec![],
    };
    let registry = ClassRegistry::build(config).unwrap();
    let dup = registry.get("DupClass").expect("DupClass must exist");
    // first_method must be present; second_method must not
    assert!(
        dup.methods.iter().any(|m| m.name == "first_method"),
        "first supplemental's first_method should win"
    );
    assert!(
        dup.methods.iter().all(|m| m.name != "second_method"),
        "second supplemental's second_method should not overwrite first"
    );
}

// ── error cases ───────────────────────────────────────────────────────────────

#[test]
fn test_supplemental_file_not_found_returns_db_load_failed() {
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![PathBuf::from("nonexistent_supplemental_xyz.json")],
        source_files: vec![],
    };
    let result = ClassRegistry::build(config);
    assert!(result.is_err(), "nonexistent supplemental file should cause an error");
    let errors = result.unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(e, RegistryError::DbLoadFailed { .. })),
        "expected DbLoadFailed for missing supplemental file"
    );
}

#[test]
fn test_supplemental_invalid_json_returns_db_load_failed() {
    let path = write_temp_json("invalid_json", "this is not json {{{");
    let config = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path],
        source_files: vec![],
    };
    let result = ClassRegistry::build(config);
    assert!(result.is_err(), "invalid supplemental JSON should cause an error");
    let errors = result.unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(e, RegistryError::DbLoadFailed { .. })),
        "expected DbLoadFailed for invalid supplemental JSON"
    );
}

// ── godot_version not changed by supplemental ─────────────────────────────────

#[test]
fn test_godot_version_unchanged_after_supplemental() {
    // Supplemental files must not alter the version reported by the builtin DB
    let json = supplemental_json("VersionTestPlugin", None);
    let path = write_temp_json("supplemental_version", &json);
    let config_with = RegistryConfig {
        builtin_db: None,
        extension_apis: vec![path],
        source_files: vec![],
    };
    let config_without = RegistryConfig::builtin_only();

    let reg_with = ClassRegistry::build(config_with).unwrap();
    let reg_without = ClassRegistry::build(config_without).unwrap();

    assert_eq!(
        reg_with.godot_version(),
        reg_without.godot_version(),
        "supplemental files must not change the reported Godot version"
    );
}
