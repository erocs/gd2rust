//! Rust + gdext backend — concrete implementations of `TypeMap`, `ApiMap`,
//! and the `rust_gdext_pipeline()` convenience constructor.
//!
//! Targets: native Rust GDExtension (.dll / .so / .dylib) for Godot 4.6.1 via the
//! `gdext` crate.

use crate::shared::InferredType;
use crate::type_map::TypeMap;
use crate::api_map::{ApiMap, MappedCall};
use crate::pipeline::Pipeline;

#[cfg(test)]
mod tests;

// ── RustGdextTypeMap ──────────────────────────────────────────────────────────

pub struct RustGdextTypeMap;

impl TypeMap for RustGdextTypeMap {
    fn map_type(&self, _ty: &InferredType) -> String {
        todo!("RustGdextTypeMap::map_type not yet implemented")
    }
}

// ── RustGdextApiMap ───────────────────────────────────────────────────────────

pub struct RustGdextApiMap;

impl ApiMap for RustGdextApiMap {
    fn map_free_call(&self, _name: &str, _arg_types: &[InferredType]) -> Option<MappedCall> {
        todo!("RustGdextApiMap::map_free_call not yet implemented")
    }

    fn map_method_call(
        &self,
        _receiver_type: &InferredType,
        _method: &str,
        _arg_types: &[InferredType],
    ) -> Option<MappedCall> {
        todo!("RustGdextApiMap::map_method_call not yet implemented")
    }
}

// ── rust_gdext_pipeline() ─────────────────────────────────────────────────────

pub fn rust_gdext_pipeline() -> Pipeline {
    Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
}
