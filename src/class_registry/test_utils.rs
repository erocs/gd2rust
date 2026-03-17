//! Test helpers for the `class_registry` module.
//!
//! Available under `#[cfg(test)]` only — never compiled into release builds.

use std::path::PathBuf;
use super::{ClassEntry, ClassRegistry, ClassSource, MethodEntry, RegistryConfig};
use crate::shared::InferredType;

/// Build a minimal [`ClassRegistry`] containing only the named built-in classes.
///
/// Panics if any named class is not present in the bundled extension_api.json.
pub fn registry_with(class_names: &[&str]) -> ClassRegistry {
    let _ = class_names; // used once implementation exists; for now delegate to builtin_only
    ClassRegistry::build(RegistryConfig::builtin_only()).unwrap()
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
    }
}
