//! Test helpers for the `class_registry` module.
//!
//! Available under `#[cfg(test)]` only — never compiled into release builds.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use super::{ClassEntry, ClassRegistry, ClassSource, MethodEntry, RegistryConfig};
use crate::shared::InferredType;

/// Build a minimal [`ClassRegistry`] containing only the named built-in classes
/// (plus their complete ancestry chains, so inheritance queries work).
///
/// Panics if any named class is not present in the bundled extension_api.json.
pub fn registry_with(class_names: &[&str]) -> ClassRegistry {
    // Build the full builtin registry first
    let full = ClassRegistry::build(RegistryConfig::builtin_only())
        .expect("embedded extension_api.json should always parse");

    if class_names.is_empty() {
        return ClassRegistry::from_map(HashMap::new(), full.version.clone());
    }

    // Collect all needed class names (requested + full ancestry of each)
    let mut needed: HashSet<String> = HashSet::new();
    for &name in class_names {
        for entry in full.inheritance_chain(name) {
            needed.insert(entry.name.clone());
        }
    }

    // Build a subset map from the full registry
    let subset: HashMap<String, ClassEntry> = needed
        .iter()
        .filter_map(|n| full.classes.get(n).map(|e| (n.clone(), e.clone())))
        .collect();

    ClassRegistry::from_map(subset, full.version.clone())
}

/// Build a [`ClassEntry`] for unit tests.
///
/// - `name` — class name
/// - `parent` — parent class name
/// - `virtual_methods` — names of virtual methods to add (no params, void return)
pub fn class_entry(name: &str, parent: &str, virtual_methods: &[&str]) -> ClassEntry {
    let methods = virtual_methods
        .iter()
        .map(|&m| MethodEntry {
            name: m.into(),
            params: vec![],
            return_type: InferredType::Void,
            is_const: false,
            is_vararg: false,
            is_virtual: true,
            is_required: false,
            is_static: false,
        })
        .collect();

    ClassEntry {
        name: name.into(),
        parent: Some(parent.into()),
        methods,
        properties: vec![],
        signals: vec![],
        source: ClassSource::UserDefined { file: PathBuf::from("test.gd") },
        is_singleton: false,
        enum_constants: HashMap::new(),
    }
}
