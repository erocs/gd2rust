//! Rust + gdext backend — concrete implementations of `TypeMap`, `ApiMap`,
//! and the `rust_gdext_pipeline()` convenience constructor.
//!
//! Targets: native Rust GDExtension (.dll / .so / .dylib) for Godot 4.6.1 via the
//! `gdext` crate. WASM / alternate language backends are tracked in `docs/roadmap.md`.
//!
//! # Types defined here
//!
//! ## `RustGdextTypeMap`
//! Implements `TypeMap`. Maps every `InferredType` variant to its gdext Rust type string.
//! See `docs/api/type-map.md` for the full mapping table.
//!
//! ## `RustGdextApiMap`
//! Implements `ApiMap`. Translates GDScript built-in free calls and method calls to
//! their Rust + gdext equivalents. Handles:
//! - Free functions: `print` → `godot_print!`, `range` → `..`, math → method calls, etc.
//! - Node self-methods: `get_node`, `add_child`, `queue_free`, `emit_signal`, etc.
//! - Singleton methods: `Input::singleton().*`, etc.
//! See `docs/api/api-map.md` for the full mapping tables.
//!
//! ## `rust_gdext_pipeline()`
//! ```text
//! pub fn rust_gdext_pipeline() -> Pipeline {
//!     Pipeline::new(Box::new(RustGdextTypeMap), Box::new(RustGdextApiMap))
//! }
//! ```
//! Re-exported from the `pipeline` module for ergonomic use in tests and the CLI.

#[cfg(test)]
mod tests;
