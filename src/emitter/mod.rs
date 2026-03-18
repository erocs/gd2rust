//! Project Emitter — writes a collection of `GeneratedSource` values to disk as a
//! complete, buildable project. Treats source text as opaque.
//!
//! See `docs/api/emitter.md` for the full API specification.

use std::path::{Path, PathBuf};
use std::ffi::OsStr;
use crate::codegen::GeneratedSource;
use crate::shared::Diagnostic;

#[cfg(test)]
mod tests;

// ── EmitterConfig ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct EmitterConfig {
    pub output_dir: PathBuf,
    pub project_name: String,
    pub format: bool,
    pub platforms: Vec<Platform>,
}

impl EmitterConfig {
    pub fn for_test(output_dir: PathBuf, project_name: &str) -> Self {
        EmitterConfig {
            output_dir,
            project_name: project_name.to_string(),
            format: false,
            platforms: vec![],
        }
    }
}

// ── Platform ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Platform {
    pub os: String,
    pub arch: String,
    pub build: String,
    pub lib_path: String,
}

impl Platform {
    pub fn native_defaults(project_name: &str) -> Vec<Platform> {
        let _ = project_name;
        vec![
            Platform {
                os: "windows".to_string(),
                arch: "x86_64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/{project_name}.dll"),
            },
            Platform {
                os: "linux".to_string(),
                arch: "x86_64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/lib{project_name}.so"),
            },
            Platform {
                os: "macos".to_string(),
                arch: "arm64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/lib{project_name}.dylib"),
            },
            Platform {
                os: "macos".to_string(),
                arch: "x86_64".to_string(),
                build: "release".to_string(),
                lib_path: format!("res://bin/lib{project_name}.dylib"),
            },
        ]
    }
}

// ── EmittedPath ───────────────────────────────────────────────────────────────

/// A wrapper around `PathBuf` used for `EmitOutput` fields that appear as the
/// right-hand side of comparisons like `*p != build_file_path` where `p: &&PathBuf`.
///
/// Because `&PathBuf: PartialEq<PathBuf>` is not in std, and the test code uses the
/// pattern `paths.iter().find(|p| *p != emit_output_field)`, this newtype provides
/// the missing `impl PartialEq<EmittedPath> for &PathBuf` (non-orphan since `EmittedPath`
/// is a local type).
#[derive(Debug, Clone)]
pub struct EmittedPath(pub PathBuf);

impl EmittedPath {
    pub fn new(path: PathBuf) -> Self {
        EmittedPath(path)
    }
}

impl std::ops::Deref for EmittedPath {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<Path> for EmittedPath {
    fn as_ref(&self) -> &Path {
        self.0.as_ref()
    }
}

impl AsRef<OsStr> for EmittedPath {
    fn as_ref(&self) -> &OsStr {
        self.0.as_ref()
    }
}

/// Allows `*p != build_file_path` in `Iterator::find` closures where
/// `p: &&PathBuf` and `build_file_path: EmittedPath`.
///
/// With `written_files: Vec<PathBuf>`, `.iter()` gives `&PathBuf` items,
/// `find(|p|...)` gives `p: &&PathBuf`, `*p: &PathBuf`, and this impl
/// provides `<&PathBuf as PartialEq<EmittedPath>>::eq`.
impl PartialEq<EmittedPath> for &PathBuf {
    fn eq(&self, other: &EmittedPath) -> bool {
        *self == &other.0
    }
}

impl PartialEq<EmittedPath> for EmittedPath {
    fn eq(&self, other: &EmittedPath) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<PathBuf> for EmittedPath {
    fn eq(&self, other: &PathBuf) -> bool {
        &self.0 == other
    }
}

impl PartialEq<EmittedPath> for PathBuf {
    fn eq(&self, other: &EmittedPath) -> bool {
        self == &other.0
    }
}

// ── EmitOutput ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct EmitOutput {
    pub project_dir: PathBuf,
    pub written_files: Vec<PathBuf>,
    pub gdextension_path: PathBuf,
    pub build_file_path: EmittedPath,
}

// ── EmitError ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum EmitError {
    CreateDir { path: PathBuf, reason: String },
    WriteFile { path: PathBuf, reason: String },
    FormatFailed { reason: String },
    DuplicateClassName { name: String },
}

impl EmitError {
    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            EmitError::CreateDir { path, reason } => {
                Diagnostic::error(
                    format!("Failed to create dir '{}': {}", path.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
            EmitError::WriteFile { path, reason } => {
                Diagnostic::error(
                    format!("Failed to write file '{}': {}", path.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
            EmitError::FormatFailed { reason } => {
                Diagnostic::error(
                    format!("Formatter failed: {reason}"),
                    crate::shared::Span::dummy(),
                )
            }
            EmitError::DuplicateClassName { name } => {
                Diagnostic::error(
                    format!("Duplicate class name: {name}"),
                    crate::shared::Span::dummy(),
                )
            }
        }
    }
}

// ── emit() ────────────────────────────────────────────────────────────────────

pub fn emit(
    _sources: Vec<GeneratedSource>,
    _config: EmitterConfig,
    _godot_version: &str,
) -> Result<EmitOutput, Vec<EmitError>> {
    todo!("emitter not yet implemented")
}
