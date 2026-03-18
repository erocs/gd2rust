//! Code Generator — traverses a fully-annotated `ast::File` and emits target-language
//! source text.
//!
//! See `docs/api/codegen.md` for the full API specification.

use std::collections::HashSet;
use crate::ast::File;
use crate::shared::{Span, Diagnostic, DiagnosticLevel, TypeEnv};
use crate::type_map::TypeMap;
use crate::api_map::ApiMap;

#[cfg(test)]
mod tests;

// ── GeneratedSource ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedSource {
    pub class_name: String,
    pub source: String,
    pub imports: Vec<String>,
    pub crate_deps: Vec<String>,
}

impl GeneratedSource {
    pub fn into_full_source(self) -> String {
        if self.imports.is_empty() {
            self.source
        } else {
            let mut out = self.imports.join("\n");
            out.push('\n');
            out.push_str(&self.source);
            out
        }
    }
}

// ── CodegenError ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum CodegenError {
    UnannotatedNode {
        description: String,
        span: Span,
    },
    InvalidOutput {
        description: String,
        span: Span,
    },
    UnsupportedConstruct {
        description: String,
        span: Span,
    },
}

impl CodegenError {
    pub fn is_fatal(&self) -> bool {
        matches!(self, CodegenError::UnannotatedNode { .. } | CodegenError::InvalidOutput { .. })
    }

    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            CodegenError::UnannotatedNode { description, span } => {
                Diagnostic::error(description.clone(), span.clone())
            }
            CodegenError::InvalidOutput { description, span } => {
                Diagnostic::error(description.clone(), span.clone())
            }
            CodegenError::UnsupportedConstruct { description, span } => {
                Diagnostic::warning(description.clone(), span.clone())
            }
        }
    }
}

// ── generate() ────────────────────────────────────────────────────────────────

pub fn generate(
    _file: &File,
    _type_env: &TypeEnv,
    _type_map: &dyn TypeMap,
    _api_map: &dyn ApiMap,
    _transpile_names: &HashSet<String>,
) -> (GeneratedSource, Vec<CodegenError>) {
    todo!("codegen not yet implemented")
}
