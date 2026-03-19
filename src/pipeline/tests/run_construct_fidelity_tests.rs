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
        "coroutine function must be decorated with #[coroutine] in emitted lib.rs; got:\n{lib}"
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
        "signal declaration must be decorated with #[signal] in emitted lib.rs; got:\n{lib}"
    );
    assert!(
        lib.contains("health_changed"),
        "signal name must appear in emitted lib.rs; got:\n{lib}"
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
        "static func 'create' must appear in emitted lib.rs; got:\n{lib}"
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
        "private helper must appear in emitted lib.rs; got:\n{lib}"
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
