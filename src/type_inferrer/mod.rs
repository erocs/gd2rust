//! Type Inferrer — annotates a parsed `ast::File` with `InferredType` values and
//! populates `is_virtual` / `virtual_trait` on every `Func`.
//!
//! See `docs/api/type-inferrer.md` for the full API specification.
//!
//! # Entry point
//! ```text
//! pub fn infer(file: ast::File, registry: &ClassRegistry) -> InferResult
//! ```
//! where [`InferResult`] is `{ file: ast::File, type_env: TypeEnv, diagnostics: Vec<Diagnostic> }`.
//!
//! Performs two passes within a single file:
//! 1. **Declaration pass** — registers top-level class vars, func signatures, signals,
//!    and inner classes into the file-local `TypeEnv`
//! 2. **Inference pass** — walks each function body, propagating types through assignments
//!    and expressions; resolves cross-class references via the `ClassRegistry`
//!
//! # Contracts
//! - Every `ClassVar`, `Const`, `Param`, `VarDecl`, and `Expr` in the returned `file`
//!   has `inferred_type` set to `Some(_)` — never left `None`
//! - Every `Func` has `inferred_return_type`, `is_virtual`, and `virtual_trait` set
//! - `is_virtual` / `virtual_trait` are derived by querying the `ClassRegistry`
//!   inheritance chain — this is the last frontend step; the backend never re-derives them
//! - `is_coroutine` is set by the parser (syntactic); the inferrer validates it here
//! - Incompatible branch types are widened to `Variant` with a `Warning` diagnostic
//! - Unresolvable types → `Variant` + `Warning`; unresolvable `extends` → `Error`
//! - `infer()` never panics
//!
//! # Errors
//! - [`TypeError`] — distinct typed error before conversion to `Diagnostic`:
//!   - `UnknownName { name, span }`
//!   - `UnknownMember { ty, member, span }`
//!   - `ArityMismatch { func_name, expected, found, span }`
//!   - `UnknownType { name, span }`
//!   - `InferenceCycle { names, span }`
//!   - `.into_diagnostic()` / `.span()`
//!
//! # `TypeEnvBuilder` (internal)
//! `pub(crate)` builder used exclusively here to construct the `TypeEnv` handed to codegen.
//! Supports `push_scope`/`pop_scope` for lexical scoping; `.build()` freezes it.
//! Defined in `shared` but accessible only within this module.

#[cfg(test)]
mod tests;
