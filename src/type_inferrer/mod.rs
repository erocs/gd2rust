//! Type Inferrer — annotates a parsed `ast::File` with `InferredType` values and
//! populates `is_virtual` / `virtual_trait` on every `Func`.
//!
//! See `docs/api/type-inferrer.md` for the full API specification.

use crate::ast::File;
use crate::class_registry::ClassRegistry;
use crate::shared::{Diagnostic, InferredType, Span, TypeEnv};

#[cfg(test)]
mod tests;

// ── TypeError ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    UnknownName {
        name: String,
        span: Span,
    },
    UnknownMember {
        ty: InferredType,
        member: String,
        span: Span,
    },
    ArityMismatch {
        func_name: String,
        expected: usize,
        found: usize,
        span: Span,
    },
    UnknownType {
        name: String,
        span: Span,
    },
    InferenceCycle {
        names: Vec<String>,
        span: Span,
    },
}

impl TypeError {
    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            TypeError::UnknownName { name, span } => {
                Diagnostic::error(format!("Unknown name: {name}"), span.clone())
            }
            TypeError::UnknownMember { ty: _, member, span } => {
                Diagnostic::error(format!("Unknown member: {member}"), span.clone())
            }
            TypeError::ArityMismatch { func_name, expected, found, span } => {
                Diagnostic::error(
                    format!("Arity mismatch for '{func_name}': expected {expected}, found {found}"),
                    span.clone(),
                )
            }
            TypeError::UnknownType { name, span } => {
                Diagnostic::error(format!("Unknown type: {name}"), span.clone())
            }
            TypeError::InferenceCycle { names, span } => {
                Diagnostic::error(format!("Inference cycle: {:?}", names), span.clone())
            }
        }
    }

    pub fn span(&self) -> &Span {
        match self {
            TypeError::UnknownName { span, .. } => span,
            TypeError::UnknownMember { span, .. } => span,
            TypeError::ArityMismatch { span, .. } => span,
            TypeError::UnknownType { span, .. } => span,
            TypeError::InferenceCycle { span, .. } => span,
        }
    }
}

// ── InferResult ───────────────────────────────────────────────────────────────

pub struct InferResult {
    pub file: File,
    pub type_env: TypeEnv,
    pub diagnostics: Vec<Diagnostic>,
}

// ── infer() ───────────────────────────────────────────────────────────────────

pub fn infer(_file: File, _registry: &ClassRegistry) -> InferResult {
    todo!("type_inferrer not yet implemented")
}
