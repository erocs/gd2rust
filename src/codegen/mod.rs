//! Code Generator — traverses a fully-annotated `ast::File` and emits target-language
//! source text.
//!
//! See `docs/api/codegen.md` for the full API specification.
//!
//! Delegates all type name translation to `TypeMap` and all built-in call translation
//! to `ApiMap`. Does not consult the `ClassRegistry` — all structural decisions
//! (`is_virtual`, `virtual_trait`, `is_coroutine`) are already encoded on the AST by
//! the Type Inferrer.
//!
//! # Entry point
//! ```text
//! pub fn generate(
//!     file: &ast::File,
//!     type_env: &TypeEnv,
//!     type_map: &dyn TypeMap,
//!     api_map: &dyn ApiMap,
//!     transpile_names: &HashSet<String>,
//! ) -> (GeneratedSource, Vec<CodegenError>)
//! ```
//! `transpile_names` — the set of user class names being transpiled in this run;
//! drives `crate_deps` population (only classes in this set are recorded as deps).
//!
//! # Output type
//! - [`GeneratedSource`] — `{ class_name, source, imports, crate_deps }`
//!   - `imports` — collected `use` statements; deduplicated by the generator
//!   - `crate_deps` — names of user-defined classes this class references (for emitter)
//!   - `into_full_source()` — prepends imports to source, ready to write
//!
//! # Errors ([`CodegenError`])
//! - `UnannotatedNode { description, span }` — **fatal**: `inferred_type` is `None`;
//!   means inferrer was skipped; `is_fatal()` returns `true`
//! - `InvalidOutput { description, span }` — **fatal**: syntactically invalid output;
//!   indicates a codegen bug; `is_fatal()` returns `true`
//! - `UnsupportedConstruct { description, span }` — **non-fatal**: emits a `// TODO`
//!   comment at the site; generation continues; `is_fatal()` returns `false`
//!
//! The pipeline gates `emit()` using `errors.iter().any(|e| e.is_fatal())`.
//!
//! # Contracts
//! - Virtual methods (read from `Func.is_virtual` / `Func.virtual_trait`) are emitted
//!   in `impl <virtual_trait> for <ClassName>`
//! - Non-virtual exported methods are emitted in the `#[godot_api] impl` block
//! - Private methods (name starts with `_`, not virtual) are plain `impl` methods
//! - Coroutine functions (`Func.is_coroutine`) receive `#[coroutine]` decoration
//! - Return type annotations are omitted when `type_map.map_void()` returns `None`
//! - `crate_deps` contains only class names present in `transpile_names`
//! - Output source is not yet formatted — caller pipes through `rustfmt` / formatter

#[cfg(test)]
mod tests;
