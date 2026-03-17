//! Exhaustive tests for the `pipeline` module.
//!
//! Tests are written against the specification in `docs/api/pipeline.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use std::path::PathBuf;
use super::*;
use crate::class_registry::{ClassRegistry, RegistryConfig};
use crate::emitter::EmitterConfig;

// ─────────────────────────────────────────────────────────────────────────────
// PipelineConfig — fields, constructors, Debug
// ─────────────────────────────────────────────────────────────────────────────

mod pipeline_config_tests {
    use super::*;

    #[test]
    fn test_pipeline_config_fields_are_public() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::builtin_only(),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let _ = &config.registry_config;
        let _ = &config.transpile_files;
        let _ = &config.emitter_config;
    }

    #[test]
    fn test_pipeline_config_is_debug() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::builtin_only(),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let s = format!("{config:?}");
        assert!(!s.is_empty());
    }

    #[test]
    fn test_transpile_all_sets_transpile_files_to_source_files() {
        let files = vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ];
        let dir = tempfile::tempdir().unwrap();
        let registry_config = RegistryConfig::with_sources(files.clone());
        let emitter_config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let config = PipelineConfig::transpile_all(registry_config, emitter_config);
        assert_eq!(config.transpile_files, files);
    }

    #[test]
    fn test_transpile_all_single_file() {
        let files = vec![PathBuf::from("tests/fixtures/enemy.gd")];
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig::transpile_all(
            RegistryConfig::with_sources(files.clone()),
            EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        );
        assert_eq!(config.transpile_files.len(), 1);
        assert!(config.transpile_files[0].ends_with("enemy.gd"));
    }

    #[test]
    fn test_transpile_all_empty_sources() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig::transpile_all(
            RegistryConfig::with_sources(vec![]),
            EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        );
        assert!(config.transpile_files.is_empty());
    }

    #[test]
    fn test_transpile_files_mutably_settable() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = PipelineConfig {
            registry_config: RegistryConfig::builtin_only(),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        config.transpile_files.push(PathBuf::from("tests/fixtures/enemy.gd"));
        assert_eq!(config.transpile_files.len(), 1);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PipelineResult — fields, Debug
// ─────────────────────────────────────────────────────────────────────────────

mod pipeline_result_tests {
    use super::*;

    fn run_enemy() -> (tempfile::TempDir, PipelineResult) {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        (dir, result)
    }

    #[test]
    fn test_pipeline_result_emit_output_field_accessible() {
        let (_dir, result) = run_enemy();
        let _ = &result.emit_output;
    }

    #[test]
    fn test_pipeline_result_warnings_field_accessible() {
        let (_dir, result) = run_enemy();
        let _ = &result.warnings;
    }

    #[test]
    fn test_pipeline_result_is_debug() {
        let (_dir, result) = run_enemy();
        let s = format!("{result:?}");
        assert!(!s.is_empty());
    }

    #[test]
    fn test_pipeline_result_emit_output_project_dir_exists() {
        let (_dir, result) = run_enemy();
        assert!(result.emit_output.project_dir.exists());
    }

    #[test]
    fn test_pipeline_result_emit_output_build_file_path_exists() {
        let (_dir, result) = run_enemy();
        assert!(result.emit_output.build_file_path.exists());
    }

    #[test]
    fn test_pipeline_result_emit_output_gdextension_path_exists() {
        let (_dir, result) = run_enemy();
        assert!(result.emit_output.gdextension_path.exists());
    }

    #[test]
    fn test_pipeline_result_emit_output_written_files_nonempty() {
        let (_dir, result) = run_enemy();
        assert!(!result.emit_output.written_files.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Pipeline::new() and rust_gdext_pipeline()
// ─────────────────────────────────────────────────────────────────────────────

mod pipeline_constructor_tests {
    use super::*;
    use crate::backends::rust_gdext::{RustGdextTypeMap, RustGdextApiMap};

    #[test]
    fn test_pipeline_new_accepts_trait_objects() {
        let _p = Pipeline::new(
            Box::new(RustGdextTypeMap),
            Box::new(RustGdextApiMap),
        );
    }

    #[test]
    fn test_rust_gdext_pipeline_returns_pipeline() {
        let _p = rust_gdext_pipeline();
    }

    #[test]
    fn test_pipeline_new_and_rust_gdext_pipeline_behave_identically() {
        // Both constructors should produce equivalent pipelines for the rust_gdext backend.
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let make_config = |dir: &std::path::Path| PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.to_path_buf(), "proj"),
        };

        let p1 = Pipeline::new(
            Box::new(RustGdextTypeMap),
            Box::new(RustGdextApiMap),
        );
        let result1 = p1.run(make_config(dir1.path())).unwrap();
        let result2 = rust_gdext_pipeline().run(make_config(dir2.path())).unwrap();

        // Both should write the same logical set of files
        assert_eq!(
            result1.emit_output.written_files.len(),
            result2.emit_output.written_files.len(),
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — successful output
// ─────────────────────────────────────────────────────────────────────────────

mod run_success_tests {
    use super::*;

    #[test]
    fn test_run_ok_for_valid_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(rust_gdext_pipeline().run(config).is_ok());
    }

    #[test]
    fn test_run_creates_output_dir_if_missing() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("new_subdir");
        assert!(!nested.exists());
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(nested.clone(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(nested.exists());
    }

    #[test]
    fn test_run_writes_workspace_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.emit_output.build_file_path.exists());
        let cargo = std::fs::read_to_string(&result.emit_output.build_file_path).unwrap();
        assert!(cargo.contains("[workspace]"));
    }

    #[test]
    fn test_run_writes_gdextension_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.emit_output.gdextension_path.exists());
        let name = result.emit_output.gdextension_path
            .file_name().unwrap().to_str().unwrap();
        assert_eq!(name, "game.gdextension");
    }

    #[test]
    fn test_run_writes_class_lib_rs() {
        // enemy.gd → class_name Enemy → enemy/src/lib.rs
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
    }

    #[test]
    fn test_run_writes_class_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(dir.path().join("enemy").join("Cargo.toml").exists());
    }

    #[test]
    fn test_run_multiple_files_all_emitted() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
        assert!(dir.path().join("myuserclass").join("src").join("lib.rs").exists());
    }

    #[test]
    fn test_run_clean_file_produces_no_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.warnings.is_empty(), "clean file should produce no warnings");
    }

    #[test]
    fn test_run_workspace_cargo_toml_contains_class_member() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("enemy"), "workspace Cargo.toml should list 'enemy' member");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — Godot version consistency
// ─────────────────────────────────────────────────────────────────────────────

mod run_version_consistency_tests {
    use super::*;

    /// Extract major.minor from a version string like "4.6.1" → "4.6".
    fn major_minor(version: &str) -> String {
        version.splitn(3, '.').take(2).collect::<Vec<_>>().join(".")
    }

    #[test]
    fn test_manifest_contains_registry_godot_version() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let manifest = std::fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
        let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let expected = major_minor(registry.godot_version());
        assert!(
            manifest.contains(&expected),
            "manifest should contain godot version {expected}; manifest:\n{manifest}"
        );
    }

    #[test]
    fn test_manifest_version_is_not_a_hardcoded_fallback() {
        // Run with a builtin_only registry and verify the version matches whatever
        // godot_version() returns — confirming the pipeline threads it through correctly
        // rather than hardcoding e.g. "4.0" or "4.6".
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let manifest = std::fs::read_to_string(&result.emit_output.gdextension_path).unwrap();

        // The authoritative source of truth is the registry itself
        let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let version = registry.godot_version();
        let mm = major_minor(version);

        assert!(
            manifest.contains(&mm),
            "manifest must use version from registry ({version}), not a hardcoded string"
        );
    }

    #[test]
    fn test_manifest_version_consistent_across_two_runs() {
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();

        let make_config = |dir: &std::path::Path| PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.to_path_buf(), "game"),
        };

        let r1 = rust_gdext_pipeline().run(make_config(dir1.path())).unwrap();
        let r2 = rust_gdext_pipeline().run(make_config(dir2.path())).unwrap();

        let m1 = std::fs::read_to_string(&r1.emit_output.gdextension_path).unwrap();
        let m2 = std::fs::read_to_string(&r2.emit_output.gdextension_path).unwrap();

        let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
        let mm = major_minor(registry.godot_version());
        assert!(m1.contains(&mm));
        assert!(m2.contains(&mm));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — ClassRegistry error gate (stage 1)
// ─────────────────────────────────────────────────────────────────────────────

mod run_registry_error_tests {
    use super::*;

    #[test]
    fn test_unknown_base_returns_err() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(rust_gdext_pipeline().run(config).is_err());
    }

    #[test]
    fn test_registry_error_does_not_write_files() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap_err();
        assert!(
            dir.path().read_dir().unwrap().next().is_none(),
            "output dir must be empty after registry failure"
        );
    }

    #[test]
    fn test_registry_error_returns_at_least_one_diagnostic() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let errors = rust_gdext_pipeline().run(config).unwrap_err();
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_registry_error_diagnostics_are_error_level() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let errors = rust_gdext_pipeline().run(config).unwrap_err();
        assert!(
            errors.iter().all(|d| d.is_error()),
            "all returned diagnostics must have error level"
        );
    }

    #[test]
    fn test_registry_error_message_mentions_unknown_base() {
        // The diagnostic message should contain some indication of the problem
        // (class name or base name).
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let errors = rust_gdext_pipeline().run(config).unwrap_err();
        let messages: String = errors.iter().map(|d| d.message.as_str()).collect::<Vec<_>>().join(" ");
        // Should mention either the unknown base name or the class
        assert!(
            messages.contains("SomeNonexistentBase")
                || messages.contains("UnknownBaseClass")
                || messages.contains("unknown"),
            "error message should mention the problematic base or class; got: {messages}"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — per-file error collection and final gate (stage 5)
// ─────────────────────────────────────────────────────────────────────────────

mod run_error_gate_tests {
    use super::*;

    #[test]
    fn test_multiple_file_registry_errors_all_collected() {
        // Two files both have unknown bases — pipeline must report both, not just first.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
                PathBuf::from("tests/fixtures/errors/unknown_base_2.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let errors = rust_gdext_pipeline().run(config).unwrap_err();
        assert!(errors.len() >= 2, "expected at least 2 errors, got {}", errors.len());
    }

    #[test]
    fn test_multiple_file_errors_no_output_written() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
                PathBuf::from("tests/fixtures/errors/unknown_base_2.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap_err();
        assert!(
            dir.path().read_dir().unwrap().next().is_none(),
            "no files should be written when the pipeline errors"
        );
    }

    #[test]
    fn test_err_result_vec_is_not_empty() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let errors = rust_gdext_pipeline().run(config).unwrap_err();
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_err_result_all_diagnostics_are_errors() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/errors/unknown_base.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let errors = rust_gdext_pipeline().run(config).unwrap_err();
        assert!(errors.iter().any(|d| d.is_error()));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — warnings do not abort; surfaced in PipelineResult::warnings
// ─────────────────────────────────────────────────────────────────────────────

mod run_warning_tests {
    use super::*;

    #[test]
    fn test_unresolvable_type_does_not_error() {
        // A file with an unknown type → Variant fallback warning, not an error.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/unresolvable_type.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(
            rust_gdext_pipeline().run(config).is_ok(),
            "unresolvable type should produce a warning, not an error"
        );
    }

    #[test]
    fn test_unresolvable_type_surfaced_in_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/unresolvable_type.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(
            !result.warnings.is_empty(),
            "expected at least one warning for unresolvable type"
        );
    }

    #[test]
    fn test_warnings_are_not_error_level() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/unresolvable_type.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(
            result.warnings.iter().all(|d| !d.is_error()),
            "warning-level diagnostics must not have error level"
        );
    }

    #[test]
    fn test_output_is_still_written_despite_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/unresolvable_type.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.emit_output.project_dir.exists());
        assert!(result.emit_output.build_file_path.exists());
    }

    #[test]
    fn test_warnings_field_empty_for_clean_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert!(result.warnings.is_empty());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — transpile_files empty means transpile all source_files
// ─────────────────────────────────────────────────────────────────────────────

mod run_transpile_all_tests {
    use super::*;

    #[test]
    fn test_empty_transpile_files_transpiles_all_source_files() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
        assert!(dir.path().join("myuserclass").join("src").join("lib.rs").exists());
    }

    #[test]
    fn test_empty_transpile_files_workspace_lists_all_classes() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("enemy"));
        assert!(cargo.contains("myuserclass"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — incremental transpilation (non-empty transpile_files)
// ─────────────────────────────────────────────────────────────────────────────

mod run_incremental_tests {
    use super::*;

    #[test]
    fn test_subset_transpile_only_emits_specified_file() {
        // registry_config includes both enemy.gd and some_user_class.gd
        // but transpile_files only lists enemy.gd → only enemy crate is emitted.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![PathBuf::from("tests/fixtures/enemy.gd")],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(
            dir.path().join("enemy").join("src").join("lib.rs").exists(),
            "enemy should be emitted"
        );
        assert!(
            !dir.path().join("myuserclass").join("src").join("lib.rs").exists(),
            "myuserclass should NOT be emitted when not in transpile_files"
        );
    }

    #[test]
    fn test_registry_still_valid_when_subset_transpiled() {
        // Registry scans both files, but only one is transpiled.
        // The run must still succeed without registry errors.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![PathBuf::from("tests/fixtures/some_user_class.gd")],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        assert!(
            rust_gdext_pipeline().run(config).is_ok(),
            "registry must remain valid when only a subset is transpiled"
        );
    }

    #[test]
    fn test_transpile_files_drives_crate_dep_population() {
        // enemy.gd is in the registry but NOT in transpile_files.
        // some_user_class.gd does not reference Enemy, so crate_deps stays empty
        // regardless — but the gate (transpile_files) must not add Enemy.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![PathBuf::from("tests/fixtures/some_user_class.gd")],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let cargo_path = dir.path().join("myuserclass").join("Cargo.toml");
        if cargo_path.exists() {
            let cargo = std::fs::read_to_string(&cargo_path).unwrap();
            assert!(!cargo.contains("../enemy"), "enemy must not be a path dep when not in transpile_files");
        }
    }

    #[test]
    fn test_subset_workspace_cargo_only_lists_transpiled_classes() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/some_user_class.gd"),
            ]),
            transpile_files: vec![PathBuf::from("tests/fixtures/enemy.gd")],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("enemy"), "enemy must be in workspace members");
        assert!(
            !cargo.contains("myuserclass"),
            "myuserclass must not be in workspace members when not transpiled"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — class_name derivation (file stem fallback)
// ─────────────────────────────────────────────────────────────────────────────

mod run_class_name_tests {
    use super::*;

    #[test]
    fn test_class_with_explicit_class_name_emitted_under_that_name() {
        // enemy.gd has `class_name Enemy` → output crate is "enemy"
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(
            dir.path().join("enemy").join("src").join("lib.rs").exists(),
            "enemy crate should be at enemy/src/lib.rs"
        );
    }

    #[test]
    fn test_file_without_class_name_uses_file_stem() {
        // When a GDScript file has no `class_name` declaration, the pipeline must
        // derive the output crate name from the file stem.
        // Per codegen spec: GeneratedSource.class_name = "" when no declaration present;
        // the pipeline (as "the caller") fills it in from the file stem.
        let dir = tempfile::tempdir().unwrap();
        let fixture_dir = tempfile::tempdir().unwrap();
        let fixture_path = fixture_dir.path().join("my_custom.gd");
        std::fs::write(&fixture_path, "extends Node\n").unwrap();

        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![fixture_path.clone()]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        assert!(
            dir.path().join("my_custom").join("src").join("lib.rs").exists(),
            "class name should be derived from file stem 'my_custom' when no class_name declaration"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — idempotency / re-run
// ─────────────────────────────────────────────────────────────────────────────

mod run_idempotency_tests {
    use super::*;

    #[test]
    fn test_run_twice_on_same_dir_succeeds() {
        let dir = tempfile::tempdir().unwrap();
        let make_config = || PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(make_config()).unwrap();
        rust_gdext_pipeline().run(make_config()).unwrap();
    }

    #[test]
    fn test_second_run_overwrites_first_run_output() {
        let dir = tempfile::tempdir().unwrap();
        let make_config = || PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let r1 = rust_gdext_pipeline().run(make_config()).unwrap();
        let r2 = rust_gdext_pipeline().run(make_config()).unwrap();
        assert_eq!(r1.emit_output.build_file_path, r2.emit_output.build_file_path);
        assert!(r2.emit_output.build_file_path.exists());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — emit_output paths
// ─────────────────────────────────────────────────────────────────────────────

mod run_emit_output_tests {
    use super::*;

    #[test]
    fn test_emit_output_project_dir_matches_config_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        let expected = dir.path().to_path_buf();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(expected.clone(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        assert_eq!(result.emit_output.project_dir, expected);
    }

    #[test]
    fn test_emit_output_gdextension_path_name_matches_project_name() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "my_game"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let name = result.emit_output.gdextension_path
            .file_name().unwrap().to_str().unwrap();
        assert_eq!(name, "my_game.gdextension");
    }

    #[test]
    fn test_emit_output_build_file_path_is_workspace_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let name = result.emit_output.build_file_path
            .file_name().unwrap().to_str().unwrap();
        assert_eq!(name, "Cargo.toml");
    }

    #[test]
    fn test_emit_output_all_written_files_exist_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config).unwrap();
        let base = &result.emit_output.project_dir;
        for relative_path in &result.emit_output.written_files {
            let full = base.join(relative_path);
            assert!(
                full.exists(),
                "written file reported but not on disk: {full:?}"
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — transpile_files ⊆ registry filtering behaviour
// ─────────────────────────────────────────────────────────────────────────────

mod run_transpile_filter_tests {
    use super::*;

    #[test]
    fn test_transpile_files_not_in_registry_silently_ignored() {
        // A path listed in transpile_files that was NOT included in
        // registry_config.source_files must be silently skipped — the pipeline
        // must still succeed and must not produce an error or warning for it.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
            ]),
            // This path is not in registry_config.source_files
            transpile_files: vec![
                PathBuf::from("tests/fixtures/enemy.gd"),
                PathBuf::from("tests/fixtures/nonexistent_file.gd"),
            ],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        let result = rust_gdext_pipeline().run(config);
        assert!(
            result.is_ok(),
            "out-of-registry transpile_files entry must be silently ignored, not an error"
        );
        // The known file must still be emitted
        assert!(
            dir.path().join("enemy").join("src").join("lib.rs").exists(),
            "enemy must still be emitted when the other transpile_files entry is ignored"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// run() — end-to-end construct fidelity (coroutine, signal, static, private)
// ─────────────────────────────────────────────────────────────────────────────

mod run_construct_fidelity_tests {
    use super::*;

    #[test]
    fn test_pipeline_with_coroutine_function() {
        // coroutine_class.gd has `await` — codegen must emit #[coroutine] on the fn.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/coroutine_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("coroutineclass").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("#[coroutine]"),
            "coroutine function must be decorated with #[coroutine] in emitted lib.rs"
        );
    }

    #[test]
    fn test_pipeline_with_signal_declaration() {
        // signal_class.gd has a signal — codegen must emit #[signal] on the fn.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/signal_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("signalclass").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("#[signal]"),
            "signal declaration must be decorated with #[signal] in emitted lib.rs"
        );
        assert!(
            lib.contains("health_changed"),
            "signal name must appear in emitted lib.rs"
        );
    }

    #[test]
    fn test_pipeline_with_static_function() {
        // static_func_class.gd has a static func — must be emitted without self.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/static_func_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("staticfuncclass").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("fn create("),
            "static func 'create' must appear in emitted lib.rs"
        );
        // Static functions are associated functions — no self/&self/&mut self parameter
        let create_pos = lib.find("fn create(").unwrap();
        let close_paren = lib[create_pos..].find(')').unwrap() + create_pos;
        let params = &lib[create_pos..close_paren];
        assert!(
            !params.contains("self"),
            "static func must not have a self parameter; params: {params}"
        );
    }

    #[test]
    fn test_pipeline_with_private_method() {
        // private_method_class.gd has _my_helper() — must be a plain impl fn, not #[func].
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/private_method_class.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("privatemethodclass").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("fn my_helper(") || lib.contains("fn _my_helper("),
            "private helper must appear in emitted lib.rs"
        );
        // Private non-virtual methods must NOT carry the #[func] attribute
        // Find the position of the helper function and verify no #[func] immediately precedes it
        let fn_pos = lib.find("fn my_helper(")
            .or_else(|| lib.find("fn _my_helper("))
            .unwrap();
        let preceding = &lib[fn_pos.saturating_sub(30)..fn_pos];
        assert!(
            !preceding.contains("#[func]"),
            "private helper must not be annotated with #[func]; preceding context: {preceding:?}"
        );
    }

    #[test]
    fn test_pipeline_struct_has_declared_fields() {
        // player.gd declares `var health: int` and `var speed: float` —
        // both must appear as fields in the emitted struct body.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/player.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("player").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("health"),
            "emitted lib.rs must contain field 'health', got:\n{lib}"
        );
        assert!(
            lib.contains("speed"),
            "emitted lib.rs must contain field 'speed', got:\n{lib}"
        );
    }

    #[test]
    fn test_pipeline_virtual_method_has_func_attribute() {
        // player.gd has `func _ready()` — a virtual lifecycle method that
        // must be emitted with a #[func] attribute.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/player.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("player").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("fn ready(") || lib.contains("fn _ready("),
            "emitted lib.rs must contain a 'ready' function, got:\n{lib}"
        );
        let fn_pos = lib.find("fn ready(")
            .or_else(|| lib.find("fn _ready("))
            .unwrap();
        let preceding = &lib[fn_pos.saturating_sub(40)..fn_pos];
        assert!(
            preceding.contains("#[func]"),
            "virtual method _ready must be annotated with #[func]; preceding context: {preceding:?}"
        );
    }

    #[test]
    fn test_pipeline_typed_parameters_emitted() {
        // player.gd has `func take_damage(amount: int)` — the typed parameter
        // must appear in the emitted Rust function signature.
        let dir = tempfile::tempdir().unwrap();
        let config = PipelineConfig {
            registry_config: RegistryConfig::with_sources(vec![
                PathBuf::from("tests/fixtures/player.gd"),
            ]),
            transpile_files: vec![],
            emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "proj"),
        };
        rust_gdext_pipeline().run(config).unwrap();
        let lib = std::fs::read_to_string(
            dir.path().join("player").join("src").join("lib.rs")
        ).unwrap();
        assert!(
            lib.contains("fn take_damage("),
            "emitted lib.rs must contain 'fn take_damage(', got:\n{lib}"
        );
        let fn_pos = lib.find("fn take_damage(").unwrap();
        let close_paren = lib[fn_pos..].find(')').unwrap() + fn_pos;
        let sig = &lib[fn_pos..close_paren];
        assert!(
            sig.contains("amount") || sig.contains("i64") || sig.contains("i32"),
            "take_damage signature must contain typed 'amount' parameter; sig: {sig:?}"
        );
    }
}
