//! Shared types used across all pipeline stages.
//!
//! See `docs/api/shared-types.md` for the full API specification.
//!
//! # Types
//!
//! ## Source locations
//! - [`Span`] — `{ file, line, col, len }`; carried by every token and AST node
//! - [`Spanned<T>`] — a value paired with its source location; used for lightweight
//!   values that are not full AST nodes (identifiers, keyword positions, etc.)
//!
//! ## Diagnostics
//! - [`DiagnosticLevel`] — `Error | Warning | Note`
//! - [`Diagnostic`] — a single compiler message: level + message + span + optional hint
//! - [`DiagnosticBag`] — accumulates diagnostics from one or more stages;
//!   `has_errors()` drives the pipeline gate before `emit()`
//!
//! ## Type system
//! - [`InferredType`] — backend-agnostic resolved type filled onto AST nodes by the
//!   Type Inferrer. Backends translate this to a concrete type string via `TypeMap`.
//!   Includes primitives (`Int`, `Float`, `Bool`), math types (`Vector2`, `Color`, `Projection`, …),
//!   collections (`TypedArray(T)`, `Dictionary`, `PackedByteArray`, …),
//!   object types (`Class(String)`, `Optional(Box<InferredType>)`),
//!   resource IDs (`Rid`), enum/bitfield types (`Enum { class, name }`, `Bitfield { class, name }`),
//!   and `Void`/`Variant`.
//! - [`TypeEnv`] — read-only type environment returned by `infer()` and consumed by
//!   the Code Generator; exposes `lookup`, `lookup_field(name)`, `lookup_return_type`,
//!   `lookup_params`
//! - `TypeEnvBuilder` — `pub(crate)` builder used exclusively by `type_inferrer`;
//!   supports `push_scope`/`pop_scope` for lexical scoping; `.build()` freezes into `TypeEnv`
//!
//! # Test helpers (`shared::test_utils`, `#[cfg(test)]` only)
//! - `span(line, col)` — build a `Span` at the given position in a fake file
//! - `err(msg)` — build a `Diagnostic::Error` with a dummy span
//! - `assert_error_count(bag, n)` — assert exactly n errors
//! - `assert_has_error(bag, substr)` — assert at least one error message contains `substr`

#[cfg(test)]
pub mod test_utils;

#[cfg(test)]
mod tests;
