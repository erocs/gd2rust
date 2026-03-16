//! Concrete backend implementations.
//!
//! Each backend provides implementations of `TypeMap`, `ApiMap`, a code generator,
//! and a project emitter for a specific target language + runtime. All four are
//! replaced together when targeting a new output language.
//!
//! # Available backends
//! - [`rust_gdext`] — Rust + gdext crate targeting Godot 4.6.1 native (.dll/.so/.dylib)

pub mod rust_gdext;
