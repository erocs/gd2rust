//! Class Registry — pre-pass that builds a unified lookup table of every class
//! the type inferrer and code generator may encounter.
//!
//! See `docs/api/class-registry.md` for the full API specification.
//!
//! Built once before any per-file transpilation via [`ClassRegistry::build`]; then passed
//! as a read-only reference to the Type Inferrer. Not consumed by the backend — all
//! frontend-derivable facts are baked onto the typed AST before codegen sees it.
//!
//! # Entry types
//! - [`ClassSource`] — `Builtin | UserDefined { file } | Extension { file }`
//! - [`ParamEntry`] — `{ name, ty: InferredType }`
//! - [`MethodEntry`] — `{ name, params, return_type, is_virtual, is_static }`
//! - [`PropertyEntry`] — `{ name, ty, is_readonly }`
//! - [`SignalEntry`] — `{ name, params }`
//! - [`ClassEntry`] — `{ name, parent, methods, properties, signals, source }`
//!
//! # Configuration
//! - [`RegistryConfig`] — controls which DB files and `.gd` source files to load:
//!   - `builtin_db: Option<PathBuf>` — defaults to the embedded `extension_api.json`
//!   - `extension_apis: Vec<PathBuf>` — additive plugin supplements
//!   - `source_files: Vec<PathBuf>` — `.gd` files to shallow-scan for user class declarations
//!   - `builtin_only()` / `with_sources(files)` convenience constructors
//!
//! # Errors
//! - [`RegistryError`] — `UnknownBase | DbLoadFailed | ScanFailed`; returned as
//!   `Result<ClassRegistry, Vec<RegistryError>>` — unresolvable base classes are fatal
//!   because an incorrect base type produces uncompilable Rust
//!   - `into_diagnostic() -> Diagnostic` — converts to a `Diagnostic` for pipeline
//!     error reporting:
//!     - `UnknownBase { class_name, base_name, .. }` → `Error` level; message contains
//!       both `class_name` and `base_name`
//!     - `DbLoadFailed { path, reason }` → `Error` level; message contains `path`
//!     - `ScanFailed { file, reason }` → `Error` level; message contains `file`
//!
//! # ClassRegistry API
//! ## Lookup
//! - `get(name)` / `is_known(name)`
//! ## Inheritance
//! - `inheritance_chain(name)` — full chain from most-derived to `Object`
//! - `is_subclass_of(candidate, target)`
//! ## Method resolution
//! - `resolve_method(class, method)` — walks inheritance chain; most-derived wins
//! - `is_virtual_method(class, method)`
//! - `virtual_trait_name(class)` → `Some("I" + class_name)` e.g. `"ICharacterBody2D"`
//! ## Property / signal resolution
//! - `resolve_property(class, prop)` / `resolve_signal(class, signal)`
//! ## Iteration
//! - `class_names()` / `user_classes()`
//! ## Metadata
//! - `godot_version()` — version string from the DB header (e.g. `"4.6.1"`);
//!   passed by `Pipeline::run()` directly to `emit()` to keep manifest in sync
//!
//! # Test helpers (`class_registry::test_utils`)
//! - `registry_with(class_names)` — minimal registry containing only named built-ins
//! - `class_entry(name, parent, virtual_methods)` — builds a `ClassEntry` for unit tests

#[cfg(test)]
mod tests;

#[cfg(test)]
pub mod test_utils;
