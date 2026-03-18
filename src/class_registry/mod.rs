//! Class Registry — pre-pass that builds a unified lookup table of every class
//! the type inferrer and code generator may encounter.
//!
//! See `docs/api/class-registry.md` for the full API specification.

use std::path::PathBuf;
use crate::shared::{InferredType, Span, Diagnostic};

#[cfg(test)]
mod tests;

#[cfg(test)]
pub mod test_utils;

// ── Entry types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum ClassSource {
    Builtin,
    UserDefined { file: PathBuf },
    Extension { file: PathBuf },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamEntry {
    pub name: String,
    pub ty: InferredType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodEntry {
    pub name: String,
    pub params: Vec<ParamEntry>,
    pub return_type: InferredType,
    pub is_virtual: bool,
    pub is_required: bool,
    pub is_static: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropertyEntry {
    pub name: String,
    pub ty: InferredType,
    pub is_readonly: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignalEntry {
    pub name: String,
    pub params: Vec<ParamEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassEntry {
    pub name: String,
    pub parent: Option<String>,
    pub methods: Vec<MethodEntry>,
    pub properties: Vec<PropertyEntry>,
    pub signals: Vec<SignalEntry>,
    pub source: ClassSource,
    pub is_singleton: bool,
}

// ── RegistryConfig ────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct RegistryConfig {
    pub builtin_db: Option<PathBuf>,
    pub extension_apis: Vec<PathBuf>,
    pub source_files: Vec<PathBuf>,
}

impl RegistryConfig {
    pub fn builtin_only() -> Self {
        RegistryConfig {
            builtin_db: None,
            extension_apis: vec![],
            source_files: vec![],
        }
    }

    pub fn with_sources(files: Vec<PathBuf>) -> Self {
        RegistryConfig {
            builtin_db: None,
            extension_apis: vec![],
            source_files: files,
        }
    }
}

// ── RegistryError ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum RegistryError {
    UnknownBase {
        class_name: String,
        base_name: String,
        span: Option<Span>,
    },
    DbLoadFailed {
        path: PathBuf,
        reason: String,
    },
    ScanFailed {
        file: PathBuf,
        reason: String,
    },
}

impl RegistryError {
    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            RegistryError::UnknownBase { class_name, base_name, span } => {
                let span = span.clone().unwrap_or_else(crate::shared::Span::dummy);
                Diagnostic::error(
                    format!("Unknown base class '{}' for '{}'", base_name, class_name),
                    span,
                )
            }
            RegistryError::DbLoadFailed { path, reason } => {
                Diagnostic::error(
                    format!("Failed to load DB '{}': {}", path.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
            RegistryError::ScanFailed { file, reason } => {
                Diagnostic::error(
                    format!("Failed to scan '{}': {}", file.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
        }
    }
}

// ── ClassRegistry ─────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct ClassRegistry {
    _private: (),
}

impl ClassRegistry {
    pub fn build(_config: RegistryConfig) -> Result<ClassRegistry, Vec<RegistryError>> {
        todo!("ClassRegistry::build not yet implemented")
    }

    pub fn get(&self, _name: &str) -> Option<&ClassEntry> {
        todo!()
    }

    pub fn is_known(&self, _name: &str) -> bool {
        todo!()
    }

    pub fn inheritance_chain(&self, _name: &str) -> Vec<&ClassEntry> {
        todo!()
    }

    pub fn is_subclass_of(&self, _candidate: &str, _target: &str) -> bool {
        todo!()
    }

    pub fn resolve_method(&self, _class: &str, _method: &str) -> Option<&MethodEntry> {
        todo!()
    }

    pub fn is_virtual_method(&self, _class: &str, _method: &str) -> bool {
        todo!()
    }

    pub fn virtual_trait_name(&self, _class: &str) -> Option<String> {
        todo!()
    }

    pub fn resolve_property(&self, _class: &str, _prop: &str) -> Option<&PropertyEntry> {
        todo!()
    }

    pub fn resolve_signal(&self, _class: &str, _signal: &str) -> Option<&SignalEntry> {
        todo!()
    }

    pub fn class_names(&self) -> impl Iterator<Item = &str> {
        std::iter::empty()
    }

    pub fn user_classes(&self) -> impl Iterator<Item = &ClassEntry> {
        std::iter::empty()
    }

    pub fn godot_version(&self) -> &str {
        todo!()
    }
}
