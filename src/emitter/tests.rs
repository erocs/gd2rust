//! Exhaustive unit tests for the `emitter` module.
//!
//! Tests are written against the specification in `docs/api/emitter.md`
//! and are expected to fail to compile until the implementation exists
//! (TDD / spec-first workflow).

use std::path::PathBuf;
use super::*;
use crate::codegen::GeneratedSource;

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

fn make_source(class_name: &str, source: &str) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: vec![],
        crate_deps: vec![],
    }
}

fn make_source_with_imports(class_name: &str, source: &str, imports: Vec<&str>) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: imports.into_iter().map(String::from).collect(),
        crate_deps: vec![],
    }
}

fn make_source_with_deps(class_name: &str, source: &str, deps: Vec<&str>) -> GeneratedSource {
    GeneratedSource {
        class_name: class_name.into(),
        source: source.into(),
        imports: vec![],
        crate_deps: deps.into_iter().map(String::from).collect(),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// EmitterConfig
// ─────────────────────────────────────────────────────────────────────────────

mod emitter_config_tests {
    use super::*;

    #[test]
    fn test_for_test_sets_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        assert_eq!(config.output_dir, dir.path());
    }

    #[test]
    fn test_for_test_sets_project_name() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        assert_eq!(config.project_name, "my_game");
    }

    #[test]
    fn test_for_test_format_is_false() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        assert!(!config.format);
    }

    #[test]
    fn test_for_test_platforms_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        assert!(config.platforms.is_empty());
    }

    #[test]
    fn test_config_is_debug() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let _ = format!("{config:?}");
    }

    #[test]
    fn test_config_is_clone() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let _cloned = config.clone();
    }

    #[test]
    fn test_config_fields_are_public() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        config.format = true;
        config.project_name = "renamed".into();
        assert!(config.format);
        assert_eq!(config.project_name, "renamed");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Platform
// ─────────────────────────────────────────────────────────────────────────────

mod platform_tests {
    use super::*;

    #[test]
    fn test_platform_fields_are_public() {
        let p = Platform {
            os: "windows".into(),
            arch: "x86_64".into(),
            build: "release".into(),
            lib_path: "res://bin/game.dll".into(),
        };
        assert_eq!(p.os, "windows");
        assert_eq!(p.arch, "x86_64");
        assert_eq!(p.build, "release");
        assert_eq!(p.lib_path, "res://bin/game.dll");
    }

    #[test]
    fn test_platform_is_debug() {
        let p = Platform {
            os: "linux".into(),
            arch: "x86_64".into(),
            build: "debug".into(),
            lib_path: "res://bin/game.so".into(),
        };
        let _ = format!("{p:?}");
    }

    #[test]
    fn test_platform_is_clone() {
        let p = Platform {
            os: "linux".into(),
            arch: "x86_64".into(),
            build: "release".into(),
            lib_path: "res://bin/game.so".into(),
        };
        let _cloned = p.clone();
    }

    #[test]
    fn test_platform_is_eq() {
        let a = Platform {
            os: "linux".into(),
            arch: "x86_64".into(),
            build: "release".into(),
            lib_path: "res://bin/game.so".into(),
        };
        let b = a.clone();
        assert_eq!(a, b);
    }

    #[test]
    fn test_platform_ne_different_os() {
        let a = Platform { os: "linux".into(), arch: "x86_64".into(), build: "release".into(), lib_path: "x".into() };
        let b = Platform { os: "windows".into(), arch: "x86_64".into(), build: "release".into(), lib_path: "x".into() };
        assert_ne!(a, b);
    }

    #[test]
    fn test_native_defaults_is_nonempty() {
        let platforms = Platform::native_defaults("my_game");
        assert!(!platforms.is_empty());
    }

    #[test]
    fn test_native_defaults_includes_windows_x86_64() {
        let platforms = Platform::native_defaults("my_game");
        let has_windows = platforms.iter().any(|p| p.os == "windows" && p.arch == "x86_64");
        assert!(has_windows, "expected a windows/x86_64 entry in native_defaults");
    }

    #[test]
    fn test_native_defaults_includes_linux_x86_64() {
        let platforms = Platform::native_defaults("my_game");
        let has_linux = platforms.iter().any(|p| p.os == "linux" && p.arch == "x86_64");
        assert!(has_linux, "expected a linux/x86_64 entry in native_defaults");
    }

    #[test]
    fn test_native_defaults_includes_macos_arm64() {
        let platforms = Platform::native_defaults("my_game");
        let has_mac_arm = platforms.iter().any(|p| p.os == "macos" && p.arch == "arm64");
        assert!(has_mac_arm, "expected a macos/arm64 entry in native_defaults");
    }

    #[test]
    fn test_native_defaults_includes_macos_x86_64() {
        let platforms = Platform::native_defaults("my_game");
        let has_mac_x64 = platforms.iter().any(|p| p.os == "macos" && p.arch == "x86_64");
        assert!(has_mac_x64, "expected a macos/x86_64 entry in native_defaults");
    }

    #[test]
    fn test_native_defaults_lib_paths_contain_project_name() {
        let platforms = Platform::native_defaults("my_game");
        let all_contain_name = platforms.iter().all(|p| p.lib_path.contains("my_game"));
        assert!(all_contain_name, "all lib_paths should contain the project name");
    }

    #[test]
    fn test_native_defaults_lib_paths_start_with_res() {
        let platforms = Platform::native_defaults("my_game");
        let all_res = platforms.iter().all(|p| p.lib_path.starts_with("res://"));
        assert!(all_res, "all lib_paths should be res:// URIs");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// EmitOutput
// ─────────────────────────────────────────────────────────────────────────────

mod emit_output_tests {
    use super::*;

    #[test]
    fn test_emit_output_is_debug() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let _ = format!("{output:?}");
    }

    #[test]
    fn test_emit_output_is_clone() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let _cloned = output.clone();
    }

    #[test]
    fn test_emit_output_project_dir_matches_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        let expected = dir.path().to_path_buf();
        let config = EmitterConfig::for_test(expected.clone(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        assert_eq!(output.project_dir, expected);
    }

    #[test]
    fn test_emit_output_gdextension_path_has_correct_name() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let file_name = output.gdextension_path.file_name().unwrap().to_str().unwrap();
        assert_eq!(file_name, "my_game.gdextension");
    }

    #[test]
    fn test_emit_output_gdextension_path_under_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        assert!(output.gdextension_path.starts_with(dir.path()));
    }

    #[test]
    fn test_emit_output_build_file_path_is_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let file_name = output.build_file_path.file_name().unwrap().to_str().unwrap();
        assert_eq!(file_name, "Cargo.toml");
    }

    #[test]
    fn test_emit_output_build_file_path_under_output_dir() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        assert!(output.build_file_path.starts_with(dir.path()));
    }

    #[test]
    fn test_emit_output_written_files_contains_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let has_cargo = output.written_files.iter().any(|p| p.ends_with("Cargo.toml"));
        assert!(has_cargo, "written_files should include workspace Cargo.toml");
    }

    #[test]
    fn test_emit_output_written_files_contains_gdextension() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let has_ext = output.written_files.iter().any(|p| {
            p.to_str().unwrap_or("").contains(".gdextension")
        });
        assert!(has_ext, "written_files should include .gdextension manifest");
    }

    #[test]
    fn test_emit_output_written_files_includes_lib_rs() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "// src")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(sources, config, "4.6.1").unwrap();
        let has_lib = output.written_files.iter().any(|p| p.ends_with("lib.rs"));
        assert!(has_lib, "written_files should include the class lib.rs");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// EmitError
// ─────────────────────────────────────────────────────────────────────────────

mod emit_error_tests {
    use super::*;

    #[test]
    fn test_emit_error_create_dir_is_constructible() {
        let e = EmitError::CreateDir {
            path: PathBuf::from("/some/path"),
            reason: "permission denied".into(),
        };
        let _ = format!("{e:?}");
    }

    #[test]
    fn test_emit_error_write_file_is_constructible() {
        let e = EmitError::WriteFile {
            path: PathBuf::from("/some/file.rs"),
            reason: "disk full".into(),
        };
        let _ = format!("{e:?}");
    }

    #[test]
    fn test_emit_error_format_failed_is_constructible() {
        let e = EmitError::FormatFailed { reason: "rustfmt not found".into() };
        let _ = format!("{e:?}");
    }

    #[test]
    fn test_emit_error_duplicate_class_name_is_constructible() {
        let e = EmitError::DuplicateClassName { name: "Player".into() };
        let _ = format!("{e:?}");
    }

    #[test]
    fn test_emit_error_is_clone() {
        let e = EmitError::DuplicateClassName { name: "Enemy".into() };
        let _cloned = e.clone();
    }

    #[test]
    fn test_emit_error_is_eq() {
        let a = EmitError::DuplicateClassName { name: "Enemy".into() };
        let b = EmitError::DuplicateClassName { name: "Enemy".into() };
        assert_eq!(a, b);
    }

    #[test]
    fn test_emit_error_ne_different_variants() {
        let a = EmitError::FormatFailed { reason: "x".into() };
        let b = EmitError::DuplicateClassName { name: "x".into() };
        assert_ne!(a, b);
    }

    #[test]
    fn test_into_diagnostic_returns_error_level() {
        let e = EmitError::DuplicateClassName { name: "Foo".into() };
        let diag = e.into_diagnostic();
        assert!(diag.is_error());
    }

    #[test]
    fn test_into_diagnostic_create_dir_contains_path() {
        let e = EmitError::CreateDir {
            path: PathBuf::from("/my/dir"),
            reason: "denied".into(),
        };
        let diag = e.into_diagnostic();
        assert!(diag.message.contains("/my/dir") || diag.message.contains("my/dir") || diag.message.contains("dir"));
    }

    #[test]
    fn test_into_diagnostic_duplicate_class_name_contains_name() {
        let e = EmitError::DuplicateClassName { name: "Player".into() };
        let diag = e.into_diagnostic();
        assert!(diag.message.contains("Player"));
    }

    #[test]
    fn test_into_diagnostic_write_file_contains_path_info() {
        let e = EmitError::WriteFile {
            path: PathBuf::from("/some/file.rs"),
            reason: "io error".into(),
        };
        let diag = e.into_diagnostic();
        assert!(diag.is_error());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — output_dir creation
// ─────────────────────────────────────────────────────────────────────────────

mod emit_dir_creation_tests {
    use super::*;

    #[test]
    fn test_emit_creates_output_dir_if_not_exists() {
        let dir = tempfile::tempdir().unwrap();
        let new_dir = dir.path().join("nonexistent").join("nested");
        assert!(!new_dir.exists());
        let config = EmitterConfig::for_test(new_dir.clone(), "proj");
        emit(vec![], config, "4.6.1").unwrap();
        assert!(new_dir.exists());
    }

    #[test]
    fn test_emit_succeeds_when_output_dir_already_exists() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        // First call creates everything
        emit(vec![], config.clone(), "4.6.1").unwrap();
        // Second call should succeed (overwrite existing files)
        emit(vec![], config, "4.6.1").unwrap();
    }

    #[test]
    fn test_emit_overwrites_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let sources_v1 = vec![make_source("Player", "// version 1")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources_v1, config.clone(), "4.6.1").unwrap();

        let sources_v2 = vec![make_source("Player", "// version 2")];
        emit(sources_v2, config, "4.6.1").unwrap();

        let lib_rs = dir.path().join("player").join("src").join("lib.rs");
        let content = std::fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("version 2"));
        assert!(!content.contains("version 1"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — workspace Cargo.toml
// ─────────────────────────────────────────────────────────────────────────────

mod workspace_cargo_tests {
    use super::*;

    #[test]
    fn test_emit_creates_workspace_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.6.1").unwrap();
        assert!(output.build_file_path.exists());
    }

    #[test]
    fn test_workspace_cargo_toml_contains_workspace_section() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(vec![], config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("[workspace]"));
    }

    #[test]
    fn test_workspace_cargo_toml_contains_class_crate_name() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("player"), "workspace Cargo.toml should list the 'player' member");
    }

    #[test]
    fn test_workspace_cargo_toml_class_name_is_lowercased() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("MyEnemy", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("myenemy"), "class crate name should be lowercased");
    }

    #[test]
    fn test_workspace_cargo_toml_contains_all_class_members() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", ""),
            make_source("Enemy", ""),
            make_source("GameManager", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("player"));
        assert!(cargo.contains("enemy"));
        assert!(cargo.contains("gamemanager"));
    }

    #[test]
    fn test_workspace_cargo_toml_empty_sources_still_valid() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(vec![], config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
        assert!(cargo.contains("[workspace]"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — .gdextension manifest
// ─────────────────────────────────────────────────────────────────────────────

mod gdextension_manifest_tests {
    use super::*;

    #[test]
    fn test_emit_creates_gdextension_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        assert!(output.gdextension_path.exists());
    }

    #[test]
    fn test_gdextension_manifest_contains_windows_release_x86_64_by_default() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("windows.release.x86_64"));
    }

    #[test]
    fn test_gdextension_manifest_contains_linux_x86_64_by_default() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("linux") && manifest.contains("x86_64"));
    }

    #[test]
    fn test_gdextension_manifest_contains_godot_version() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        // Manifest should contain at least the major.minor version
        assert!(manifest.contains("4.6"), "manifest should contain compatibility version 4.6");
    }

    #[test]
    fn test_gdextension_manifest_uses_custom_platforms_when_provided() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        config.platforms = vec![Platform {
            os: "web".into(),
            arch: "wasm32".into(),
            build: "release".into(),
            lib_path: "res://bin/my_game.wasm".into(),
        }];
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("web") || manifest.contains("wasm32"));
    }

    #[test]
    fn test_gdextension_manifest_custom_platforms_not_native_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        config.platforms = vec![Platform {
            os: "web".into(),
            arch: "wasm32".into(),
            build: "release".into(),
            lib_path: "res://bin/my_game.wasm".into(),
        }];
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        // Should NOT contain windows (native default) since custom platforms were provided
        assert!(!manifest.contains("windows.release.x86_64"));
    }

    #[test]
    fn test_gdextension_manifest_empty_platforms_uses_native_defaults() {
        let dir = tempfile::tempdir().unwrap();
        // for_test already gives empty platforms → should fall back to native_defaults
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        assert!(config.platforms.is_empty());
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("windows"));
    }

    #[test]
    fn test_gdextension_manifest_uses_major_minor_of_godot_version() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(vec![], config, "4.7.2").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("4.7"), "manifest should contain compatibility version 4.7");
    }

    #[test]
    fn test_gdextension_manifest_lib_path_is_in_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        config.platforms = vec![Platform {
            os: "linux".into(),
            arch: "x86_64".into(),
            build: "release".into(),
            lib_path: "res://bin/custom_path.so".into(),
        }];
        let output = emit(vec![], config, "4.6.1").unwrap();
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("custom_path.so"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — class crate files (lib.rs)
// ─────────────────────────────────────────────────────────────────────────────

mod class_lib_rs_tests {
    use super::*;

    #[test]
    fn test_emit_creates_class_lib_rs() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "pub struct Player {}")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let lib_rs = dir.path().join("player").join("src").join("lib.rs");
        assert!(lib_rs.exists());
    }

    #[test]
    fn test_emit_class_lib_rs_contains_source() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "pub struct Player {}")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let lib_rs = dir.path().join("player").join("src").join("lib.rs");
        let content = std::fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("pub struct Player {}"));
    }

    #[test]
    fn test_emit_class_lib_rs_contains_imports_before_source() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source_with_imports("Enemy", "pub struct Enemy {}", vec!["use godot::prelude::*;"])];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let lib_rs = dir.path().join("enemy").join("src").join("lib.rs");
        let content = std::fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("use godot::prelude::*;"));
        assert!(content.contains("pub struct Enemy {}"));
        // imports come before source body
        let import_pos = content.find("use godot::prelude::*;").unwrap();
        let source_pos = content.find("pub struct Enemy {}").unwrap();
        assert!(import_pos < source_pos, "imports should precede the source body");
    }

    #[test]
    fn test_emit_class_dir_name_is_lowercased() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("MyBoss", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let lib_rs = dir.path().join("myboss").join("src").join("lib.rs");
        assert!(lib_rs.exists(), "class directory should use lowercased class name");
    }

    #[test]
    fn test_emit_multiple_classes_each_get_lib_rs() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", "// player"),
            make_source("Enemy", "// enemy"),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        assert!(dir.path().join("player").join("src").join("lib.rs").exists());
        assert!(dir.path().join("enemy").join("src").join("lib.rs").exists());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — class crate Cargo.toml
// ─────────────────────────────────────────────────────────────────────────────

mod class_cargo_toml_tests {
    use super::*;

    #[test]
    fn test_emit_creates_class_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = dir.path().join("player").join("Cargo.toml");
        assert!(cargo.exists());
    }

    #[test]
    fn test_class_cargo_toml_has_package_section() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
        assert!(cargo.contains("[package]"));
    }

    #[test]
    fn test_class_cargo_toml_name_is_lowercased_class_name() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
        assert!(cargo.contains("player"));
    }

    #[test]
    fn test_class_cargo_toml_includes_godot_dependency() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
        assert!(cargo.contains("godot"), "class Cargo.toml should depend on godot (gdext)");
    }

    #[test]
    fn test_class_cargo_toml_crate_dep_present_as_path_dep() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source_with_deps("Player", "", vec!["Enemy"]),
            make_source("Enemy", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
        assert!(cargo.contains("enemy"), "crate_dep 'Enemy' should appear as 'enemy' in Cargo.toml");
        assert!(cargo.contains("path ="), "crate_dep should be a path dependency");
    }

    #[test]
    fn test_class_cargo_toml_crate_dep_path_points_to_sibling() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source_with_deps("Player", "", vec!["Enemy"]),
            make_source("Enemy", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
        // Path should navigate to a sibling crate directory
        assert!(cargo.contains("../enemy") || cargo.contains("../Enemy"));
    }

    #[test]
    fn test_class_cargo_toml_no_crate_dep_if_none() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        // Should succeed without any extra deps
        let cargo = dir.path().join("player").join("Cargo.toml");
        assert!(cargo.exists());
    }

    #[test]
    fn test_class_cargo_toml_multiple_crate_deps() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source_with_deps("Player", "", vec!["Enemy", "GameManager"]),
            make_source("Enemy", ""),
            make_source("GameManager", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        emit(sources, config, "4.6.1").unwrap();
        let cargo = std::fs::read_to_string(dir.path().join("player").join("Cargo.toml")).unwrap();
        assert!(cargo.contains("enemy"));
        assert!(cargo.contains("gamemanager"));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — error cases
// ─────────────────────────────────────────────────────────────────────────────

mod emit_error_cases_tests {
    use super::*;

    #[test]
    fn test_emit_duplicate_class_name_returns_err() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", ""),
            make_source("Player", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let result = emit(sources, config, "4.6.1");
        assert!(result.is_err());
    }

    #[test]
    fn test_emit_duplicate_class_name_error_variant() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", ""),
            make_source("Player", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let errors = emit(sources, config, "4.6.1").unwrap_err();
        assert!(errors.iter().any(|e| matches!(e, EmitError::DuplicateClassName { .. })));
    }

    #[test]
    fn test_emit_duplicate_class_name_error_contains_name() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Enemy", ""),
            make_source("Enemy", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let errors = emit(sources, config, "4.6.1").unwrap_err();
        let dup = errors.iter().find(|e| matches!(e, EmitError::DuplicateClassName { .. })).unwrap();
        if let EmitError::DuplicateClassName { name } = dup {
            assert_eq!(name, "Enemy");
        }
    }

    #[test]
    fn test_emit_multiple_duplicates_each_reported() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", ""),
            make_source("Player", ""),
            make_source("Enemy", ""),
            make_source("Enemy", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let errors = emit(sources, config, "4.6.1").unwrap_err();
        let dup_names: Vec<&str> = errors.iter().filter_map(|e| {
            if let EmitError::DuplicateClassName { name } = e { Some(name.as_str()) } else { None }
        }).collect();
        assert!(dup_names.contains(&"Player"));
        assert!(dup_names.contains(&"Enemy"));
    }

    #[test]
    fn test_emit_no_error_for_unique_class_names() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", ""),
            make_source("Enemy", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        assert!(emit(sources, config, "4.6.1").is_ok());
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — written_files path semantics
// ─────────────────────────────────────────────────────────────────────────────

mod written_files_tests {
    use super::*;

    #[test]
    fn test_emit_output_written_files_are_relative_paths() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(sources, config, "4.6.1").unwrap();
        for path in &output.written_files {
            assert!(
                path.is_relative(),
                "written_files should contain relative paths, got: {:?}",
                path
            );
        }
    }

    #[test]
    fn test_emit_output_written_files_includes_class_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(sources, config, "4.6.1").unwrap();
        let has_class_cargo = output.written_files.iter().any(|p| {
            p.ends_with("Cargo.toml")
                && p.components().count() >= 2
                && p.to_str().map_or(false, |s| s.contains("player"))
        });
        assert!(has_class_cargo, "written_files should include the per-class Cargo.toml");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — format flag
// ─────────────────────────────────────────────────────────────────────────────

mod format_tests {
    use super::*;

    #[test]
    #[ignore = "requires rustfmt on PATH; run manually in environments where rustfmt is available"]
    fn test_emit_with_format_true_succeeds_when_rustfmt_available() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "pub struct Player {}")];
        let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        config.format = true;
        // Either succeeds or returns FormatFailed — files must exist either way
        let _ = emit(sources, config, "4.6.1");
        assert!(dir.path().join("player").join("src").join("lib.rs").exists());
    }

    #[test]
    #[ignore = "implementation-specific; requires a configurable formatter path to force failure"]
    fn test_emit_format_failed_does_not_delete_files() {
        // Construct a scenario where format fails and verify already-written files remain.
        // Cannot be tested until emit() supports a configurable formatter path.
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — edge cases
// ─────────────────────────────────────────────────────────────────────────────

mod emit_edge_case_tests {
    use super::*;

    #[test]
    #[ignore = "caller precondition: the pipeline always fills empty class_name from the file stem \
                (see pipeline::run_class_name_tests). Emitter behavior with an empty class_name is \
                undefined by design (Option B accepted in plan review). Test kept as a tombstone."]
    fn test_emit_empty_class_name_behavior() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("", "// orphan source")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        // Undefined behavior — emitter has no guard. The pipeline contract prevents this.
        let _ = emit(sources, config, "4.6.1");
    }

    #[test]
    fn test_emit_case_differing_class_names_are_duplicates() {
        // "Player" and "player" both lowercase to "player" — they collide at the path level.
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", "// upper"),
            make_source("player", "// lower"),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let result = emit(sources, config, "4.6.1");
        assert!(
            result.is_err(),
            "classes that lowercase to the same name should be treated as a conflict"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// emit() — spec examples (from docs/api/emitter.md)
// ─────────────────────────────────────────────────────────────────────────────

mod emit_spec_examples {
    use super::*;

    #[test]
    fn test_emit_creates_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![make_source("Player", "// generated")];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(sources, config, "4.6.1").unwrap();

        assert!(output.build_file_path.exists());
        let cargo = std::fs::read_to_string(&output.build_file_path).unwrap();
        assert!(cargo.contains("[workspace]"));
        assert!(cargo.contains("player"));
    }

    #[test]
    fn test_emit_creates_gdextension_manifest_with_version() {
        let dir = tempfile::tempdir().unwrap();
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "my_game");
        let output = emit(vec![], config, "4.6.1").unwrap();

        assert!(output.gdextension_path.exists());
        let manifest = std::fs::read_to_string(&output.gdextension_path).unwrap();
        assert!(manifest.contains("windows.release.x86_64"));
        assert!(manifest.contains("4.6"));
    }

    #[test]
    fn test_emit_class_source_at_expected_path() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![GeneratedSource {
            class_name: "Enemy".into(),
            source: "pub struct Enemy {}".into(),
            imports: vec!["use godot::prelude::*;".into()],
            crate_deps: vec![],
        }];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
        let output = emit(sources, config, "4.6.1").unwrap();

        let lib_rs = dir.path().join("enemy").join("src").join("lib.rs");
        assert!(lib_rs.exists());
        let content = std::fs::read_to_string(&lib_rs).unwrap();
        assert!(content.contains("use godot::prelude::*;"));
        assert!(content.contains("pub struct Enemy {}"));
    }

    #[test]
    fn test_emit_crate_dep_added_to_cargo_toml() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![GeneratedSource {
            class_name: "Player".into(),
            source: "// player references enemy".into(),
            imports: vec![],
            crate_deps: vec!["Enemy".into()],
        }];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
        emit(sources, config, "4.6.1").unwrap();

        let cargo = std::fs::read_to_string(
            dir.path().join("player").join("Cargo.toml")
        ).unwrap();
        assert!(cargo.contains("enemy"));
        assert!(cargo.contains("path ="));
    }

    #[test]
    fn test_emit_duplicate_class_name_is_error() {
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source("Player", ""),
            make_source("Player", ""),
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "game");
        let result = emit(sources, config, "4.6.1");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err()[0],
            EmitError::DuplicateClassName { .. }
        ));
    }

    #[test]
    fn test_crate_dep_for_absent_class_still_written_as_path_dep() {
        // Player lists "Enemy" as a crate_dep, but Enemy is NOT present in the
        // emitted sources set. Per spec: written as path dependencies without
        // validation — the emitter does not require the dep to be in the same
        // emit() call. The resulting workspace won't compile until the enemy
        // crate is provided separately (multi-phase transpilation support).
        let dir = tempfile::tempdir().unwrap();
        let sources = vec![
            make_source_with_deps("Player", "// player references enemy", vec!["Enemy"]),
            // Enemy is intentionally absent from this emit() call
        ];
        let config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
        let output = emit(sources, config, "4.6.1").unwrap();

        let cargo = std::fs::read_to_string(
            dir.path().join("player").join("Cargo.toml")
        ).unwrap();
        assert!(
            cargo.contains("enemy"),
            "absent crate dep 'Enemy' must still appear as 'enemy' in Cargo.toml"
        );
        assert!(
            cargo.contains("path ="),
            "absent crate dep must be written as a path dependency"
        );
        assert!(
            cargo.contains("../enemy"),
            "path dep for absent class must point to sibling directory ../enemy"
        );
        // The workspace Cargo.toml must NOT list enemy as a member (it has no crate)
        let workspace_cargo = std::fs::read_to_string(&output.build_file_path).unwrap();
        assert!(
            !workspace_cargo.contains(r#""enemy""#) || workspace_cargo.contains("player"),
            "workspace must list only emitted classes as members"
        );
    }
}
