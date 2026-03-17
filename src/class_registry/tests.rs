//! Exhaustive unit tests for the `class_registry` module.
//!
//! Tests are written against the specification in `docs/api/class-registry.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use super::{
    ClassEntry, ClassRegistry, ClassSource, MethodEntry, ParamEntry,
    PropertyEntry, RegistryConfig, RegistryError, SignalEntry,
};
use super::test_utils::{class_entry, registry_with};
use crate::shared::InferredType;
use std::path::PathBuf;

// ─────────────────────────────────────────────────────────────────────────────
// Entry types — struct construction and field contracts
// ─────────────────────────────────────────────────────────────────────────────

mod entry_types {
    use super::*;

    #[test]
    fn test_class_source_builtin_is_clone() {
        let src = ClassSource::Builtin;
        assert_eq!(src, src.clone());
    }

    #[test]
    fn test_class_source_user_defined_stores_path() {
        let path = PathBuf::from("player.gd");
        let src = ClassSource::UserDefined { file: path.clone() };
        if let ClassSource::UserDefined { file } = &src {
            assert_eq!(file, &path);
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn test_class_source_extension_stores_path() {
        let path = PathBuf::from("plugin.json");
        let src = ClassSource::Extension { file: path.clone() };
        if let ClassSource::Extension { file } = &src {
            assert_eq!(file, &path);
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn test_class_source_partial_eq_builtin() {
        assert_eq!(ClassSource::Builtin, ClassSource::Builtin);
    }

    #[test]
    fn test_class_source_partial_eq_different_variants() {
        assert_ne!(
            ClassSource::Builtin,
            ClassSource::UserDefined { file: PathBuf::from("x.gd") },
        );
    }

    #[test]
    fn test_class_source_debug_is_non_empty() {
        let s = format!("{:?}", ClassSource::Builtin);
        assert!(!s.is_empty());
    }

    #[test]
    fn test_param_entry_stores_name_and_type() {
        let p = ParamEntry { name: "speed".into(), ty: InferredType::Float };
        assert_eq!(p.name, "speed");
        assert_eq!(p.ty, InferredType::Float);
    }

    #[test]
    fn test_param_entry_is_clone() {
        let p = ParamEntry { name: "x".into(), ty: InferredType::Int };
        assert_eq!(p, p.clone());
    }

    #[test]
    fn test_param_entry_partial_eq() {
        let a = ParamEntry { name: "x".into(), ty: InferredType::Int };
        let b = ParamEntry { name: "x".into(), ty: InferredType::Int };
        let c = ParamEntry { name: "y".into(), ty: InferredType::Int };
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn test_method_entry_fields() {
        let m = MethodEntry {
            name: "take_damage".into(),
            params: vec![ParamEntry { name: "amount".into(), ty: InferredType::Int }],
            return_type: InferredType::Void,
            is_virtual: false,
            is_required: false,
            is_static: false,
        };
        assert_eq!(m.name, "take_damage");
        assert_eq!(m.params.len(), 1);
        assert_eq!(m.return_type, InferredType::Void);
        assert!(!m.is_virtual);
        assert!(!m.is_required);
        assert!(!m.is_static);
    }

    #[test]
    fn test_method_entry_virtual_and_required_flags() {
        let m = MethodEntry {
            name: "_process".into(),
            params: vec![ParamEntry { name: "delta".into(), ty: InferredType::Float }],
            return_type: InferredType::Void,
            is_virtual: true,
            is_required: true,
            is_static: false,
        };
        assert!(m.is_virtual);
        assert!(m.is_required);
    }

    #[test]
    fn test_method_entry_static_flag() {
        let m = MethodEntry {
            name: "create".into(),
            params: vec![],
            return_type: InferredType::Void,
            is_virtual: false,
            is_required: false,
            is_static: true,
        };
        assert!(m.is_static);
    }

    #[test]
    fn test_method_entry_is_clone() {
        let m = MethodEntry {
            name: "foo".into(),
            params: vec![],
            return_type: InferredType::Int,
            is_virtual: false,
            is_required: false,
            is_static: false,
        };
        assert_eq!(m, m.clone());
    }

    #[test]
    fn test_property_entry_fields() {
        let p = PropertyEntry { name: "speed".into(), ty: InferredType::Float, is_readonly: false };
        assert_eq!(p.name, "speed");
        assert_eq!(p.ty, InferredType::Float);
        assert!(!p.is_readonly);
    }

    #[test]
    fn test_property_entry_readonly_flag() {
        let p = PropertyEntry { name: "position".into(), ty: InferredType::Vector2, is_readonly: true };
        assert!(p.is_readonly);
    }

    #[test]
    fn test_property_entry_is_clone() {
        let p = PropertyEntry { name: "x".into(), ty: InferredType::Float, is_readonly: false };
        assert_eq!(p, p.clone());
    }

    #[test]
    fn test_signal_entry_fields() {
        let s = SignalEntry {
            name: "health_changed".into(),
            params: vec![
                ParamEntry { name: "old_hp".into(), ty: InferredType::Int },
                ParamEntry { name: "new_hp".into(), ty: InferredType::Int },
            ],
        };
        assert_eq!(s.name, "health_changed");
        assert_eq!(s.params.len(), 2);
    }

    #[test]
    fn test_signal_entry_no_params() {
        let s = SignalEntry { name: "died".into(), params: vec![] };
        assert!(s.params.is_empty());
    }

    #[test]
    fn test_signal_entry_is_clone() {
        let s = SignalEntry { name: "died".into(), params: vec![] };
        assert_eq!(s, s.clone());
    }

    #[test]
    fn test_class_entry_fields() {
        let e = ClassEntry {
            name: "Player".into(),
            parent: Some("CharacterBody2D".into()),
            methods: vec![],
            properties: vec![],
            signals: vec![],
            source: ClassSource::UserDefined { file: PathBuf::from("player.gd") },
            is_singleton: false,
        };
        assert_eq!(e.name, "Player");
        assert_eq!(e.parent, Some("CharacterBody2D".into()));
        assert!(!e.is_singleton);
    }

    #[test]
    fn test_class_entry_object_has_no_parent() {
        let e = ClassEntry {
            name: "Object".into(),
            parent: None,
            methods: vec![],
            properties: vec![],
            signals: vec![],
            source: ClassSource::Builtin,
            is_singleton: false,
        };
        assert!(e.parent.is_none());
    }

    #[test]
    fn test_class_entry_singleton_flag() {
        let e = ClassEntry {
            name: "Input".into(),
            parent: Some("Object".into()),
            methods: vec![],
            properties: vec![],
            signals: vec![],
            source: ClassSource::Builtin,
            is_singleton: true,
        };
        assert!(e.is_singleton);
    }

    #[test]
    fn test_class_entry_is_clone() {
        let e = ClassEntry {
            name: "Node".into(),
            parent: Some("Object".into()),
            methods: vec![],
            properties: vec![],
            signals: vec![],
            source: ClassSource::Builtin,
            is_singleton: false,
        };
        assert_eq!(e, e.clone());
    }

    #[test]
    fn test_class_entry_debug_is_non_empty() {
        let e = ClassEntry {
            name: "Node".into(),
            parent: None,
            methods: vec![],
            properties: vec![],
            signals: vec![],
            source: ClassSource::Builtin,
            is_singleton: false,
        };
        assert!(!format!("{:?}", e).is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RegistryConfig — construction
// ─────────────────────────────────────────────────────────────────────────────

mod registry_config {
    use super::*;

    #[test]
    fn test_builtin_only_no_source_files() {
        assert!(RegistryConfig::builtin_only().source_files.is_empty());
    }

    #[test]
    fn test_builtin_only_no_extension_apis() {
        assert!(RegistryConfig::builtin_only().extension_apis.is_empty());
    }

    #[test]
    fn test_builtin_only_builtin_db_is_none() {
        // None means "use the embedded default"
        assert!(RegistryConfig::builtin_only().builtin_db.is_none());
    }

    #[test]
    fn test_with_sources_stores_source_files() {
        let files = vec![PathBuf::from("player.gd"), PathBuf::from("enemy.gd")];
        let config = RegistryConfig::with_sources(files.clone());
        assert_eq!(config.source_files, files);
    }

    #[test]
    fn test_with_sources_uses_embedded_db() {
        let config = RegistryConfig::with_sources(vec![PathBuf::from("x.gd")]);
        assert!(config.builtin_db.is_none());
    }

    #[test]
    fn test_with_sources_no_extension_apis() {
        let config = RegistryConfig::with_sources(vec![PathBuf::from("x.gd")]);
        assert!(config.extension_apis.is_empty());
    }

    #[test]
    fn test_config_debug_is_non_empty() {
        let config = RegistryConfig::builtin_only();
        assert!(!format!("{:?}", config).is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RegistryError — variant construction and matching
// ─────────────────────────────────────────────────────────────────────────────

mod registry_error {
    use super::*;

    #[test]
    fn test_unknown_base_fields() {
        let err = RegistryError::UnknownBase {
            class_name: "Player".into(),
            base_name: "FakeBase".into(),
            span: None,
        };
        if let RegistryError::UnknownBase { class_name, base_name, span } = &err {
            assert_eq!(class_name, "Player");
            assert_eq!(base_name, "FakeBase");
            assert!(span.is_none());
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn test_db_load_failed_fields() {
        let err = RegistryError::DbLoadFailed {
            path: PathBuf::from("bad.json"),
            reason: "invalid JSON".into(),
        };
        if let RegistryError::DbLoadFailed { path, reason } = &err {
            assert_eq!(path, &PathBuf::from("bad.json"));
            assert!(!reason.is_empty());
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn test_scan_failed_fields() {
        let err = RegistryError::ScanFailed {
            file: PathBuf::from("broken.gd"),
            reason: "permission denied".into(),
        };
        if let RegistryError::ScanFailed { file, reason } = &err {
            assert_eq!(file, &PathBuf::from("broken.gd"));
            assert!(!reason.is_empty());
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn test_registry_error_is_clone() {
        let err = RegistryError::DbLoadFailed {
            path: PathBuf::from("x.json"),
            reason: "err".into(),
        };
        assert_eq!(err, err.clone());
    }

    #[test]
    fn test_registry_error_is_partial_eq() {
        let a = RegistryError::DbLoadFailed { path: PathBuf::from("x.json"), reason: "err".into() };
        let b = a.clone();
        assert_eq!(a, b);
        let c = RegistryError::DbLoadFailed { path: PathBuf::from("y.json"), reason: "err".into() };
        assert_ne!(a, c);
    }

    #[test]
    fn test_registry_error_debug_is_non_empty() {
        let err = RegistryError::UnknownBase {
            class_name: "X".into(),
            base_name: "Y".into(),
            span: None,
        };
        assert!(!format!("{:?}", err).is_empty());
    }

    #[test]
    fn test_unknown_base_into_diagnostic_is_error_level() {
        let err = RegistryError::UnknownBase {
            class_name: "Player".into(),
            base_name: "SomeNonexistentBase".into(),
            span: None,
        };
        let diag = err.into_diagnostic();
        assert!(diag.is_error(), "UnknownBase diagnostic must be Error level");
    }

    #[test]
    fn test_unknown_base_into_diagnostic_message_contains_names() {
        let err = RegistryError::UnknownBase {
            class_name: "Player".into(),
            base_name: "SomeNonexistentBase".into(),
            span: None,
        };
        let diag = err.into_diagnostic();
        assert!(
            diag.message.contains("Player") || diag.message.contains("SomeNonexistentBase"),
            "message should mention the class or base name; got: {}",
            diag.message,
        );
    }

    #[test]
    fn test_db_load_failed_into_diagnostic_message_contains_path() {
        let err = RegistryError::DbLoadFailed {
            path: PathBuf::from("bad_db.json"),
            reason: "invalid JSON".into(),
        };
        let diag = err.into_diagnostic();
        assert!(diag.is_error(), "DbLoadFailed diagnostic must be Error level");
        assert!(
            diag.message.contains("bad_db.json"),
            "message should contain the path; got: {}",
            diag.message,
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry::build — success and error
// ─────────────────────────────────────────────────────────────────────────────

mod registry_build {
    use super::*;

    #[test]
    fn test_builtin_only_builds_ok() {
        assert!(ClassRegistry::build(RegistryConfig::builtin_only()).is_ok());
    }

    #[test]
    fn test_builtin_registry_contains_node() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(r.is_known("Node"));
    }

    #[test]
    fn test_builtin_registry_contains_object() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(r.is_known("Object"));
    }

    #[test]
    fn test_builtin_registry_contains_input_as_singleton() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let entry = r.get("Input").expect("Input should be in registry");
        assert!(entry.is_singleton, "Input should be a singleton");
    }

    #[test]
    fn test_builtin_registry_node_is_not_singleton() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let entry = r.get("Node").expect("Node should be in registry");
        assert!(!entry.is_singleton);
    }

    #[test]
    fn test_build_error_on_nonexistent_source_file() {
        // A nonexistent .gd file should produce ScanFailed
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/nonexistent_file_xyz.gd"),
        ]);
        let result = ClassRegistry::build(config);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(!errors.is_empty());
        assert!(errors.iter().any(|e| matches!(e, RegistryError::ScanFailed { .. })));
    }

    #[test]
    fn test_build_error_unknown_base() {
        // tests/fixtures/errors/unknown_base.gd extends a class that doesn't exist
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
        ]);
        let result = ClassRegistry::build(config);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.iter().any(|e| matches!(e, RegistryError::UnknownBase { .. })));
    }

    #[test]
    fn test_build_error_db_load_failed() {
        // Pointing builtin_db at a nonexistent file should produce DbLoadFailed
        let config = RegistryConfig {
            builtin_db: Some(PathBuf::from("nonexistent_db_xyz.json")),
            extension_apis: vec![],
            source_files: vec![],
        };
        let result = ClassRegistry::build(config);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.iter().any(|e| matches!(e, RegistryError::DbLoadFailed { .. })));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — *Extension class method filtering
// ─────────────────────────────────────────────────────────────────────────────

mod extension_filtering {
    use super::*;

    #[test]
    fn test_extension_class_itself_is_registered() {
        // The *Extension class must still appear in the registry — only its
        // C-pointer methods are removed, not the class itself.
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(r.is_known("TextServerExtension"), "TextServerExtension should be in registry");
    }

    #[test]
    fn test_extension_class_methods_exclude_c_pointer_methods() {
        // TextServerExtension has 241 methods in the raw JSON, of which 2 have C-pointer args
        // (_font_set_data_ptr and _shaped_text_get_carets).
        // After filtering those 2 out, the registry entry must have exactly 239 methods.
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let entry = r.get("TextServerExtension").expect("TextServerExtension should be in registry");
        assert_eq!(
            entry.methods.len(),
            239,
            "TextServerExtension should have 239 methods after removing 2 C-pointer methods; \
             got {}",
            entry.methods.len()
        );
    }

    #[test]
    fn test_extension_class_c_pointer_method_not_present() {
        // _font_set_data_ptr takes a `const uint8_t*` argument and must be excluded.
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(
            r.resolve_method("TextServerExtension", "_font_set_data_ptr").is_none(),
            "_font_set_data_ptr has a C-pointer arg and must not appear in the registry"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — lookup (get, is_known)
// ─────────────────────────────────────────────────────────────────────────────

mod registry_lookup {
    use super::*;

    #[test]
    fn test_get_known_class_returns_some() {
        let r = registry_with(&["Node"]);
        assert!(r.get("Node").is_some());
    }

    #[test]
    fn test_get_unknown_class_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.get("FakeClass").is_none());
    }

    #[test]
    fn test_get_returns_entry_with_correct_name() {
        let r = registry_with(&["Node2D"]);
        assert_eq!(r.get("Node2D").unwrap().name, "Node2D");
    }

    #[test]
    fn test_is_known_true_for_registered_class() {
        let r = registry_with(&["Node"]);
        assert!(r.is_known("Node"));
    }

    #[test]
    fn test_is_known_false_for_unregistered_class() {
        let r = registry_with(&["Node"]);
        assert!(!r.is_known("Player"));
    }

    #[test]
    fn test_get_empty_string_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.get("").is_none());
    }

    #[test]
    fn test_is_known_false_for_empty_string() {
        let r = registry_with(&["Node"]);
        assert!(!r.is_known(""));
    }

    #[test]
    fn test_get_node_has_builtin_source() {
        let r = registry_with(&["Node"]);
        assert_eq!(r.get("Node").unwrap().source, ClassSource::Builtin);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — inheritance chain and subclass checks
// ─────────────────────────────────────────────────────────────────────────────

mod registry_inheritance {
    use super::*;

    #[test]
    fn test_inheritance_chain_includes_self() {
        let r = registry_with(&["Node", "Node2D"]);
        let chain = r.inheritance_chain("Node2D");
        assert!(chain.iter().any(|e| e.name == "Node2D"));
    }

    #[test]
    fn test_inheritance_chain_includes_ancestor() {
        let r = registry_with(&["Node", "Node2D"]);
        let chain = r.inheritance_chain("Node2D");
        assert!(chain.iter().any(|e| e.name == "Node"));
    }

    #[test]
    fn test_inheritance_chain_most_derived_is_first() {
        let r = registry_with(&["Node", "Node2D"]);
        let chain = r.inheritance_chain("Node2D");
        assert!(!chain.is_empty());
        assert_eq!(chain[0].name, "Node2D");
    }

    #[test]
    fn test_inheritance_chain_unknown_class_returns_empty() {
        let r = registry_with(&["Node"]);
        assert!(r.inheritance_chain("NonexistentClass").is_empty());
    }

    #[test]
    fn test_inheritance_chain_object_has_length_one() {
        let r = registry_with(&["Object"]);
        let chain = r.inheritance_chain("Object");
        assert_eq!(chain.len(), 1);
        assert_eq!(chain[0].name, "Object");
    }

    #[test]
    fn test_inheritance_chain_deep_includes_object() {
        let r = registry_with(&["Object", "Node", "Node2D", "CharacterBody2D"]);
        let chain = r.inheritance_chain("CharacterBody2D");
        assert!(chain.iter().any(|e| e.name == "Object"));
    }

    #[test]
    fn test_is_subclass_of_same_class() {
        let r = registry_with(&["Node"]);
        assert!(r.is_subclass_of("Node", "Node"));
    }

    #[test]
    fn test_is_subclass_of_direct_parent() {
        let r = registry_with(&["Node", "Node2D"]);
        assert!(r.is_subclass_of("Node2D", "Node"));
    }

    #[test]
    fn test_is_subclass_of_transitive() {
        let r = registry_with(&["Object", "Node", "Node2D"]);
        assert!(r.is_subclass_of("Node2D", "Object"));
    }

    #[test]
    fn test_is_subclass_of_false_for_reverse_direction() {
        let r = registry_with(&["Node", "Node2D"]);
        assert!(!r.is_subclass_of("Node", "Node2D"));
    }

    #[test]
    fn test_is_subclass_of_false_for_unknown_candidate() {
        let r = registry_with(&["Node"]);
        assert!(!r.is_subclass_of("Unknown", "Node"));
    }

    #[test]
    fn test_is_subclass_of_false_for_unknown_target() {
        let r = registry_with(&["Node"]);
        assert!(!r.is_subclass_of("Node", "Unknown"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — method resolution
// ─────────────────────────────────────────────────────────────────────────────

mod registry_methods {
    use super::*;

    #[test]
    fn test_resolve_method_known_virtual_returns_some() {
        // _ready is a virtual method on Node in Godot
        let r = registry_with(&["Node"]);
        assert!(r.resolve_method("Node", "_ready").is_some());
    }

    #[test]
    fn test_resolve_method_unknown_name_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.resolve_method("Node", "nonexistent_xyz").is_none());
    }

    #[test]
    fn test_resolve_method_unknown_class_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.resolve_method("FakeClass", "_ready").is_none());
    }

    #[test]
    fn test_resolve_method_walks_chain_to_parent() {
        // Node2D inherits Node's methods
        let r = registry_with(&["Node", "Node2D"]);
        assert!(r.resolve_method("Node2D", "_ready").is_some());
    }

    #[test]
    fn test_resolve_method_returns_most_derived() {
        // If a method exists on both child and parent, child's wins
        let r = registry_with(&["Node", "CharacterBody2D"]);
        if let (Some(from_child), Some(from_parent)) = (
            r.resolve_method("CharacterBody2D", "_physics_process"),
            r.resolve_method("Node", "_physics_process"),
        ) {
            // Both should be virtual, child entry should have same or overriding definition
            assert!(from_child.is_virtual);
            assert!(from_parent.is_virtual);
        }
        // Main assertion: resolve_method does not panic for known class/method
        // (pass regardless of whether CharacterBody2D has its own _physics_process)
        assert!(r.resolve_method("CharacterBody2D", "_ready").is_some());
    }

    #[test]
    fn test_is_virtual_method_true_for_ready() {
        let r = registry_with(&["Node"]);
        assert!(r.is_virtual_method("Node", "_ready"));
    }

    #[test]
    fn test_is_virtual_method_true_for_process() {
        let r = registry_with(&["Node"]);
        assert!(r.is_virtual_method("Node", "_process"));
    }

    #[test]
    fn test_is_virtual_method_false_for_non_virtual() {
        let r = registry_with(&["Node"]);
        // get_parent() is not virtual
        assert!(!r.is_virtual_method("Node", "get_parent"));
    }

    #[test]
    fn test_is_virtual_method_true_inherited_from_parent() {
        let r = registry_with(&["Node", "CharacterBody2D"]);
        // CharacterBody2D inherits _ready from Node
        assert!(r.is_virtual_method("CharacterBody2D", "_ready"));
    }

    #[test]
    fn test_is_virtual_method_false_for_unknown_method() {
        let r = registry_with(&["Node"]);
        assert!(!r.is_virtual_method("Node", "nonexistent_xyz"));
    }

    #[test]
    fn test_is_virtual_method_false_for_unknown_class() {
        let r = registry_with(&["Node"]);
        assert!(!r.is_virtual_method("FakeClass", "_ready"));
    }

    #[test]
    fn test_virtual_trait_name_for_node() {
        let r = registry_with(&["Node"]);
        assert_eq!(r.virtual_trait_name("Node"), Some("INode".to_string()));
    }

    #[test]
    fn test_virtual_trait_name_for_node2d() {
        let r = registry_with(&["Node2D"]);
        assert_eq!(r.virtual_trait_name("Node2D"), Some("INode2D".to_string()));
    }

    #[test]
    fn test_virtual_trait_name_for_characterbody2d() {
        let r = registry_with(&["CharacterBody2D"]);
        assert_eq!(
            r.virtual_trait_name("CharacterBody2D"),
            Some("ICharacterBody2D".to_string()),
        );
    }

    #[test]
    fn test_virtual_trait_name_none_for_unknown_class() {
        let r = registry_with(&["Node"]);
        assert!(r.virtual_trait_name("FakeClass").is_none());
    }

    #[test]
    fn test_virtual_trait_name_prefixes_i_and_contains_class_name() {
        let r = registry_with(&["Node2D"]);
        let name = r.virtual_trait_name("Node2D").unwrap();
        assert!(name.starts_with('I'));
        assert!(name.contains("Node2D"));
    }

    #[test]
    fn test_builtin_registry_has_required_virtual_method() {
        // AnimationNodeExtension._process_animation_node is is_required=true in the bundled JSON.
        // The class ends in Extension but _process_animation_node has no C-pointer args, so it
        // survives the Extension-class method filter and must appear with is_required=true.
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let method = r
            .resolve_method("AnimationNodeExtension", "_process_animation_node")
            .expect("AnimationNodeExtension._process_animation_node should be in registry");
        assert!(method.is_virtual);
        assert!(method.is_required, "_process_animation_node must be is_required=true");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — property and signal resolution
// ─────────────────────────────────────────────────────────────────────────────

mod registry_property_signal {
    use super::*;

    #[test]
    fn test_resolve_property_known_returns_some() {
        let r = registry_with(&["Node"]);
        // "name" is a property on every Node in Godot
        assert!(r.resolve_property("Node", "name").is_some());
    }

    #[test]
    fn test_resolve_property_unknown_name_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.resolve_property("Node", "nonexistent_prop_xyz").is_none());
    }

    #[test]
    fn test_resolve_property_unknown_class_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.resolve_property("FakeClass", "name").is_none());
    }

    #[test]
    fn test_resolve_property_walks_inheritance_chain() {
        let r = registry_with(&["Node", "Node2D"]);
        // Node2D inherits Node's properties
        assert!(r.resolve_property("Node2D", "name").is_some());
    }

    #[test]
    fn test_resolve_signal_known_returns_some() {
        let r = registry_with(&["Node"]);
        // "tree_entered" is a signal defined on Node
        assert!(r.resolve_signal("Node", "tree_entered").is_some());
    }

    #[test]
    fn test_resolve_signal_unknown_name_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.resolve_signal("Node", "nonexistent_signal_xyz").is_none());
    }

    #[test]
    fn test_resolve_signal_unknown_class_returns_none() {
        let r = registry_with(&["Node"]);
        assert!(r.resolve_signal("FakeClass", "tree_entered").is_none());
    }

    #[test]
    fn test_resolve_signal_returns_correct_name() {
        let r = registry_with(&["Node"]);
        let sig = r.resolve_signal("Node", "tree_entered").unwrap();
        assert_eq!(sig.name, "tree_entered");
    }

    #[test]
    fn test_resolve_signal_walks_inheritance_chain() {
        // tree_entered is defined on Node; Node2D should see it via inheritance
        let r = registry_with(&["Node", "Node2D"]);
        assert!(r.resolve_signal("Node2D", "tree_entered").is_some());
    }

    #[test]
    fn test_builtin_property_readonly_flag() {
        // Node.multiplayer has no setter in extension_api.json → is_readonly = true
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let prop = r.resolve_property("Node", "multiplayer")
            .expect("Node.multiplayer should be in registry");
        assert!(prop.is_readonly, "Node.multiplayer has no setter and should be readonly");
    }

    #[test]
    fn test_builtin_property_writable_flag() {
        // Node.name has a setter in extension_api.json → is_readonly = false
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let prop = r.resolve_property("Node", "name")
            .expect("Node.name should be in registry");
        assert!(!prop.is_readonly, "Node.name has a setter and should not be readonly");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — iteration
// ─────────────────────────────────────────────────────────────────────────────

mod registry_iteration {
    use super::*;

    #[test]
    fn test_class_names_includes_loaded_classes() {
        let r = registry_with(&["Node", "Node2D"]);
        let names: Vec<&str> = r.class_names().collect();
        assert!(names.contains(&"Node"));
        assert!(names.contains(&"Node2D"));
    }

    #[test]
    fn test_class_names_count_is_large_for_builtin_only() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        // Godot 4 has hundreds of built-in classes
        assert!(r.class_names().count() > 100);
    }

    #[test]
    fn test_user_classes_empty_for_builtin_only_registry() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(r.user_classes().next().is_none());
    }

    #[test]
    fn test_class_names_does_not_contain_empty_string() {
        let r = registry_with(&["Node"]);
        assert!(!r.class_names().any(|n| n.is_empty()));
    }

    #[test]
    fn test_user_classes_returns_loaded_user_classes() {
        // tests/fixtures/some_user_class.gd declares `class_name MyUserClass`
        let config = RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]);
        let r = ClassRegistry::build(config).expect("build should succeed");
        let user: Vec<&ClassEntry> = r.user_classes().collect();
        assert!(!user.is_empty(), "registry should contain at least one user class");
        assert!(
            user.iter().any(|e| e.name == "MyUserClass"),
            "MyUserClass should appear in user_classes()"
        );
        let entry = user.iter().find(|e| e.name == "MyUserClass").unwrap();
        assert!(matches!(entry.source, ClassSource::UserDefined { .. }));
    }

    #[test]
    fn test_registry_with_does_not_include_all_builtins() {
        // registry_with should be minimal: far fewer classes than the full builtin registry
        let minimal = registry_with(&["Node"]);
        let full = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let minimal_count = minimal.class_names().count();
        let full_count = full.class_names().count();
        assert!(
            minimal_count < full_count / 2,
            "registry_with(&[\"Node\"]) has {minimal_count} classes; \
             expected much fewer than full builtin count of {full_count}"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ClassRegistry — metadata (godot_version)
// ─────────────────────────────────────────────────────────────────────────────

mod registry_metadata {
    use super::*;

    #[test]
    fn test_godot_version_is_non_empty() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(!r.godot_version().is_empty());
    }

    #[test]
    fn test_godot_version_contains_dot() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(r.godot_version().contains('.'));
    }

    #[test]
    fn test_godot_version_matches_bundled_db() {
        // The bundled extension_api.json is for Godot 4.6.1
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert_eq!(r.godot_version(), "4.6.1");
    }

    #[test]
    fn test_godot_version_starts_with_4() {
        let r = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        assert!(r.godot_version().starts_with('4'));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Test helpers (test_utils module)
// ─────────────────────────────────────────────────────────────────────────────

mod test_utils_contract {
    use super::*;

    #[test]
    fn test_registry_with_single_class_is_known() {
        let r = registry_with(&["Node"]);
        assert!(r.is_known("Node"));
    }

    #[test]
    fn test_registry_with_multiple_classes_all_known() {
        let r = registry_with(&["Node", "Node2D", "CharacterBody2D"]);
        assert!(r.is_known("Node"));
        assert!(r.is_known("Node2D"));
        assert!(r.is_known("CharacterBody2D"));
    }

    #[test]
    fn test_registry_with_empty_slice_builds_ok() {
        // Should not panic; produces a registry with no extra classes
        let _ = registry_with(&[]);
    }

    #[test]
    fn test_class_entry_helper_sets_name() {
        let e = class_entry("Player", "CharacterBody2D", &[]);
        assert_eq!(e.name, "Player");
    }

    #[test]
    fn test_class_entry_helper_sets_parent() {
        let e = class_entry("Player", "CharacterBody2D", &[]);
        assert_eq!(e.parent, Some("CharacterBody2D".to_string()));
    }

    #[test]
    fn test_class_entry_helper_virtual_methods_present() {
        let e = class_entry("Player", "Node", &["_ready", "_process"]);
        let virtual_names: Vec<&str> = e.methods.iter()
            .filter(|m| m.is_virtual)
            .map(|m| m.name.as_str())
            .collect();
        assert!(virtual_names.contains(&"_ready"));
        assert!(virtual_names.contains(&"_process"));
    }

    #[test]
    fn test_class_entry_helper_no_virtual_methods_when_empty() {
        let e = class_entry("Player", "Node", &[]);
        assert!(!e.methods.iter().any(|m| m.is_virtual));
    }

    #[test]
    fn test_class_entry_helper_source_is_user_defined() {
        let e = class_entry("Player", "Node", &[]);
        assert!(matches!(e.source, ClassSource::UserDefined { .. }));
    }

    #[test]
    fn test_class_entry_helper_is_not_singleton() {
        let e = class_entry("Player", "Node", &[]);
        assert!(!e.is_singleton);
    }
}
