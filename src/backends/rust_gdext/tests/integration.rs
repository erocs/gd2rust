use super::*;
use std::fs;

fn run_enemy() -> (tempfile::TempDir, crate::pipeline::PipelineResult) {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    (dir, result)
}

fn find_class_cargo_toml(result: &crate::pipeline::PipelineResult, class_dir: &str) -> PathBuf {
    result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains(class_dir)
                && p.file_name().unwrap_or_default() == "Cargo.toml"
                && *p != result.emit_output.build_file_path
        })
        .cloned()
        .expect("expected class Cargo.toml in written_files")
}

fn find_lib_rs(result: &crate::pipeline::PipelineResult, class_dir: &str) -> PathBuf {
    result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains(class_dir)
                && p.file_name().unwrap_or_default() == "lib.rs"
        })
        .cloned()
        .expect("expected class lib.rs in written_files")
}

fn run_player() -> (tempfile::TempDir, crate::pipeline::PipelineResult) {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/player.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    (dir, result)
}

#[test]
fn test_output_dir_exists_after_run() {
    let (dir, _result) = run_enemy();
    assert!(dir.path().exists());
}

#[test]
fn test_workspace_cargo_toml_exists() {
    let (_dir, result) = run_enemy();
    assert!(result.emit_output.build_file_path.exists());
}

#[test]
fn test_workspace_cargo_toml_contains_workspace_section() {
    let (_dir, result) = run_enemy();
    let content = fs::read_to_string(&result.emit_output.build_file_path).unwrap();
    assert!(
        content.contains("[workspace]"),
        "workspace Cargo.toml must contain [workspace], got:\n{content}"
    );
}

#[test]
fn test_workspace_cargo_toml_lists_enemy_member() {
    let (_dir, result) = run_enemy();
    let content = fs::read_to_string(&result.emit_output.build_file_path).unwrap();
    // class name "Enemy" → crate dir "enemy"
    assert!(
        content.contains("enemy"),
        "workspace Cargo.toml must list 'enemy' member, got:\n{content}"
    );
}

#[test]
fn test_gdextension_manifest_exists() {
    let (_dir, result) = run_enemy();
    assert!(result.emit_output.gdextension_path.exists());
}

#[test]
fn test_gdextension_manifest_name_is_game() {
    let (_dir, result) = run_enemy();
    let file_name = result.emit_output.gdextension_path
        .file_name().unwrap().to_str().unwrap();
    assert_eq!(file_name, "game.gdextension");
}

#[test]
fn test_class_cargo_toml_exists() {
    let (_dir, result) = run_enemy();
    let class_cargo = result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains("enemy")
                && p.file_name().unwrap_or_default() == "Cargo.toml"
                && *p != result.emit_output.build_file_path
        });
    assert!(class_cargo.is_some(), "expected enemy/Cargo.toml in written_files");
}

#[test]
fn test_class_cargo_toml_has_godot_dependency() {
    let (_dir, result) = run_enemy();
    let class_cargo = result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains("enemy")
                && p.file_name().unwrap_or_default() == "Cargo.toml"
                && *p != result.emit_output.build_file_path
        })
        .unwrap();
    let content = fs::read_to_string(class_cargo).unwrap();
    assert!(
        content.contains("godot"),
        "class Cargo.toml must declare a 'godot' dependency, got:\n{content}"
    );
}

#[test]
fn test_class_lib_rs_exists() {
    let (_dir, result) = run_enemy();
    let lib_rs = result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains("enemy")
                && p.file_name().unwrap_or_default() == "lib.rs"
        });
    assert!(lib_rs.is_some(), "expected enemy/src/lib.rs in written_files");
}

#[test]
fn test_class_lib_rs_contains_godot_prelude_import() {
    let (_dir, result) = run_enemy();
    let lib_rs = result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains("enemy")
                && p.file_name().unwrap_or_default() == "lib.rs"
        })
        .unwrap();
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("use godot::prelude::*"),
        "lib.rs must import godot::prelude::*, got:\n{content}"
    );
}

#[test]
fn test_class_lib_rs_contains_struct_definition() {
    let (_dir, result) = run_enemy();
    let lib_rs = result.emit_output.written_files
        .iter()
        .find(|p| {
            p.to_str().unwrap_or("").contains("enemy")
                && p.file_name().unwrap_or_default() == "lib.rs"
        })
        .unwrap();
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("Enemy"),
        "lib.rs must contain 'Enemy' struct definition, got:\n{content}"
    );
}

#[test]
fn test_gdextension_manifest_contains_godot_version() {
    let (_dir, result) = run_enemy();
    let content = fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
    // Must contain a semver-like version string (major.minor)
    assert!(
        content.contains("4."),
        "gdextension manifest must contain Godot version '4.x', got:\n{content}"
    );
}

#[test]
fn test_pipeline_run_is_idempotent() {
    // Running the pipeline twice on the same output dir must succeed both times.
    let dir = tempfile::tempdir().unwrap();
    let make_config = || PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    assert!(rust_gdext_pipeline().run(make_config()).is_ok());
    assert!(rust_gdext_pipeline().run(make_config()).is_ok());
}

#[test]
fn test_pipeline_run_multiple_classes() {
    // Two source files → two class crates in the workspace.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let lib_rs_count = result.emit_output.written_files
        .iter()
        .filter(|p| p.file_name().unwrap_or_default() == "lib.rs")
        .count();
    assert_eq!(lib_rs_count, 2, "expected one lib.rs per class; got {lib_rs_count}");
}

#[test]
fn test_all_written_files_exist_on_disk() {
    let (_dir, result) = run_enemy();
    for path in &result.emit_output.written_files {
        assert!(
            path.exists(),
            "written_files entry {path:?} does not exist on disk"
        );
    }
}

// ── Output content tests ─────────────────────────────────────────────────

#[test]
fn test_class_cargo_toml_has_crate_type_cdylib() {
    let (_dir, result) = run_enemy();
    let cargo = find_class_cargo_toml(&result, "enemy");
    let content = fs::read_to_string(cargo).unwrap();
    assert!(
        content.contains("cdylib"),
        "class Cargo.toml must contain 'cdylib' crate-type, got:\n{content}",
    );
}

#[test]
fn test_class_lib_rs_contains_godot_class_derive() {
    let (_dir, result) = run_enemy();
    let lib_rs = find_lib_rs(&result, "enemy");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("GodotClass"),
        "lib.rs must contain #[derive(GodotClass)], got:\n{content}",
    );
}

#[test]
fn test_class_lib_rs_contains_ibase_impl() {
    // The emitted lib.rs must contain an impl block for the godot-rs
    // IBase (e.g., INode, INode2D, ICharacterBody2D, or the generic IBase).
    let (_dir, result) = run_enemy();
    let lib_rs = find_lib_rs(&result, "enemy");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("impl I"),
        "lib.rs must contain an 'impl I<BaseClass>' block, got:\n{content}",
    );
}

#[test]
fn test_gdextension_manifest_has_configuration_section() {
    let (_dir, result) = run_enemy();
    let content = fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
    assert!(
        content.contains("[configuration]"),
        "gdextension manifest must contain [configuration], got:\n{content}",
    );
}

#[test]
fn test_gdextension_manifest_has_libraries_section() {
    let (_dir, result) = run_enemy();
    let content = fs::read_to_string(&result.emit_output.gdextension_path).unwrap();
    assert!(
        content.contains("[libraries]"),
        "gdextension manifest must contain [libraries], got:\n{content}",
    );
}

#[test]
fn test_workspace_cargo_toml_lists_both_members_for_multiple_classes() {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let content = fs::read_to_string(&result.emit_output.build_file_path).unwrap();
    assert!(
        content.contains("enemy"),
        "workspace Cargo.toml must list 'enemy', got:\n{content}",
    );
    // some_user_class.gd → class crate dir derived from the class name in that file.
    // The workspace must list at least 2 members.
    let member_count = result.emit_output.written_files
        .iter()
        .filter(|p| {
            p.file_name().unwrap_or_default() == "Cargo.toml"
                && *p != result.emit_output.build_file_path
        })
        .count();
    assert_eq!(
        member_count, 2,
        "expected 2 class Cargo.toml files for 2-class run, got {member_count}",
    );
}

#[test]
fn test_pipeline_transpile_files_filter() {
    // Two files in the registry but only one listed in transpile_files
    // → only one lib.rs should be emitted.
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
            PathBuf::from("tests/fixtures/some_user_class.gd"),
        ]),
        transpile_files: vec![
            PathBuf::from("tests/fixtures/enemy.gd"),
        ],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    let lib_rs_count = result.emit_output.written_files
        .iter()
        .filter(|p| p.file_name().unwrap_or_default() == "lib.rs")
        .count();
    assert_eq!(
        lib_rs_count, 1,
        "transpile_files filter must produce exactly 1 lib.rs, got {lib_rs_count}",
    );
}

#[test]
fn test_player_fixture_struct_fields() {
    // player.gd declares `var health: int` and `var speed: float` —
    // both must appear in the emitted lib.rs struct body.
    let (_dir, result) = run_player();
    let lib_rs = find_lib_rs(&result, "player");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("health"),
        "lib.rs must contain field 'health', got:\n{content}"
    );
    assert!(
        content.contains("speed"),
        "lib.rs must contain field 'speed', got:\n{content}"
    );
}

#[test]
fn test_player_fixture_virtual_method_has_func_attribute() {
    // Phase 3: virtual lifecycle methods must NOT have #[func].
    // They are plain trait impl methods in the virtual trait impl block.
    let (_dir, result) = run_player();
    let lib_rs = find_lib_rs(&result, "player");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("fn ready(") || content.contains("fn _ready("),
        "lib.rs must contain a 'ready' function, got:\n{content}"
    );
}

#[test]
fn test_player_fixture_typed_params() {
    // player.gd has `func take_damage(amount: int)` — typed param must
    // appear in the emitted Rust function signature.
    let (_dir, result) = run_player();
    let lib_rs = find_lib_rs(&result, "player");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("fn take_damage("),
        "lib.rs must contain 'fn take_damage(', got:\n{content}"
    );
    let fn_pos = content.find("fn take_damage(").unwrap();
    let close_paren = content[fn_pos..].find(')').unwrap() + fn_pos;
    let sig = &content[fn_pos..close_paren];
    assert!(
        sig.contains("amount") || sig.contains("i64") || sig.contains("i32"),
        "take_damage signature must contain typed 'amount' parameter; sig: {sig:?}"
    );
}

// ── Phase 3 integration smoke tests ──────────────────────────────────────────

fn run_fixture(fixture_path: &str) -> (tempfile::TempDir, crate::pipeline::PipelineResult) {
    let dir = tempfile::tempdir().unwrap();
    let config = PipelineConfig {
        registry_config: RegistryConfig::with_sources(vec![
            PathBuf::from(fixture_path),
        ]),
        transpile_files: vec![],
        emitter_config: EmitterConfig::for_test(dir.path().to_path_buf(), "game"),
    };
    let result = rust_gdext_pipeline().run(config).unwrap();
    (dir, result)
}

#[test]
fn test_tool_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/tool_class.gd");
}

#[test]
fn test_onready_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/onready_class.gd");
}

#[test]
fn test_match_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/match_class.gd");
}

#[test]
fn test_inner_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/inner_class.gd");
}

#[test]
fn test_static_var_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/static_var_class.gd");
}

// ── Phase 4 — coroutine integration tests ────────────────────────────────────

#[test]
fn test_coroutine_class_pipeline_runs() {
    let (_dir, _result) = run_fixture("tests/fixtures/coroutine_class.gd");
}

#[test]
fn test_coroutine_class_lib_rs_uses_co_await() {
    let (_dir, result) = run_fixture("tests/fixtures/coroutine_class.gd");
    let lib_rs = find_lib_rs(&result, "coroutineclass");
    let content = fs::read_to_string(lib_rs).unwrap();
    assert!(
        content.contains("co_await!"),
        "lib.rs must contain co_await!, got:\n{content}"
    );
}

#[test]
fn test_coroutine_class_cargo_toml_has_gdext_coroutines() {
    let (_dir, result) = run_fixture("tests/fixtures/coroutine_class.gd");
    let cargo = find_class_cargo_toml(&result, "coroutineclass");
    let content = fs::read_to_string(cargo).unwrap();
    assert!(
        content.contains("gdext_coroutines"),
        "class Cargo.toml must contain gdext_coroutines, got:\n{content}"
    );
}
