//! Exhaustive unit tests for the `class_registry` module.
//!
//! Tests are written against the specification in `docs/api/class-registry.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! This module is split into submodules under `tests/` for maintainability.

use super::{
    ClassEntry, ClassRegistry, ClassSource, MethodEntry, ParamEntry,
    PropertyEntry, RegistryConfig, RegistryError, SignalEntry,
};
use super::test_utils::{class_entry, registry_with};
use crate::shared::InferredType;
use std::path::PathBuf;

// ─────────────────────────────────────────────────────────────────────────────
// Submodules
// ─────────────────────────────────────────────────────────────────────────────

mod entry_types;
mod registry_config;
mod registry_error;
mod registry_build;
mod extension_filtering;
mod registry_lookup;
mod registry_inheritance;
mod registry_methods;
mod registry_property_signal;
mod registry_iteration;
mod registry_metadata;
mod test_utils_contract;

// ── Phase 11 tests ────────────────────────────────────────────────────────────
mod cross_file_scan_tests;

// ── Phase 16 tests ────────────────────────────────────────────────────────────
mod supplemental_api;
