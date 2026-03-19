//! Exhaustive unit tests for the `type_map` module.
//!
//! Tests are written against the specification in `docs/api/type-map.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).
//!
//! This test suite is split across submodule files in the `tests/` directory:
//! each `mod <name>;` declaration below corresponds to `tests/<name>.rs`.

use super::TypeMap;
use crate::shared::InferredType;
use crate::backends::rust_gdext::RustGdextTypeMap;

// ─────────────────────────────────────────────────────────────────────────────
// Mock TypeMap — verifies trait default method delegation
// ─────────────────────────────────────────────────────────────────────────────

/// A minimal mock that records the *last* InferredType passed to map_type.
/// Used to verify that the default trait methods delegate correctly.
struct MockTypeMap {
    /// If set, map_type returns this string regardless of the input type.
    fixed_output: String,
}

impl MockTypeMap {
    fn fixed(output: &str) -> Self {
        Self { fixed_output: output.to_string() }
    }
}

impl TypeMap for MockTypeMap {
    fn map_type(&self, _ty: &InferredType) -> String {
        self.fixed_output.clone()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Submodule declarations
// ─────────────────────────────────────────────────────────────────────────────

mod trait_defaults;
mod rust_gdext_primitives;
mod rust_gdext_math_types;
mod rust_gdext_collections;
mod rust_gdext_object_types;
mod rust_gdext_misc;
mod rust_gdext_void_annotation;
mod rust_gdext_convenience_methods;
mod trait_object_usage;
mod rust_gdext_enum_bitfield;
mod snake_case_conversion;
