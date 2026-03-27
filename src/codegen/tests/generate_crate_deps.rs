use super::*;

#[test]
fn test_crate_deps_empty_for_builtin_types_only() {
    let src = full_pipeline("extends Node\nvar speed: float\n");
    assert!(src.crate_deps.is_empty());
}

#[test]
fn test_crate_deps_populated_for_user_class_field_in_transpile_set() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex("extends Node\nvar target: Enemy\n", PathBuf::from("test.gd"));
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(src.crate_deps.contains(&"Enemy".to_string()));
}

#[test]
fn test_crate_deps_excludes_user_class_not_in_transpile_set() {
    // Enemy exists as a user class but is NOT in transpile_names — must be excluded from deps
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex("extends Node\nvar target: Enemy\n", PathBuf::from("test.gd"));
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names: HashSet<String> = HashSet::new(); // Enemy NOT in set
    let (src, _errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!src.crate_deps.contains(&"Enemy".to_string()));
}

#[test]
fn test_crate_deps_no_duplicates() {
    // Even if a class is referenced multiple times, it appears only once in crate_deps
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let source = "extends Node\nvar target1: Enemy\nvar target2: Enemy\n";
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    let enemy_count = src.crate_deps.iter().filter(|d| d.as_str() == "Enemy").count();
    assert_eq!(enemy_count, 1, "Enemy should appear exactly once in crate_deps");
}

// The following tests are active (no #[ignore]).

#[test]
fn test_crate_deps_populated_from_method_param_type() {
    // func foo(enemy: Enemy) — Enemy in transpile_names → should appear in crate_deps
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc foo(enemy: Enemy) -> void:\n    pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(
        src.crate_deps.contains(&"Enemy".to_string()),
        "Enemy used as param type should be in crate_deps"
    );
}

#[test]
fn test_crate_deps_populated_from_method_return_type() {
    // func get_enemy() -> Enemy — Enemy in transpile_names → should appear in crate_deps
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc get_enemy() -> Enemy:\n    pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(
        src.crate_deps.contains(&"Enemy".to_string()),
        "Enemy used as return type should be in crate_deps"
    );
}

// ── Multiple params / combined field + method sources ─────────────────────────

#[test]
fn test_crate_deps_from_multiple_method_params() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
        PathBuf::from("tests/fixtures/player.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc foo(e: Enemy, p: Player) -> void:\n    pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string(), "Player".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(src.crate_deps.contains(&"Enemy".to_string()), "Enemy should be in crate_deps");
    assert!(src.crate_deps.contains(&"Player".to_string()), "Player should be in crate_deps");
    let enemy_count = src.crate_deps.iter().filter(|d| d.as_str() == "Enemy").count();
    let player_count = src.crate_deps.iter().filter(|d| d.as_str() == "Player").count();
    assert_eq!(enemy_count, 1, "Enemy should appear exactly once");
    assert_eq!(player_count, 1, "Player should appear exactly once");
}

#[test]
fn test_crate_deps_param_not_in_transpile_set_excluded() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc foo(e: Enemy) -> void:\n    pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names: HashSet<String> = HashSet::new();
    let (src, _errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!src.crate_deps.contains(&"Enemy".to_string()), "Enemy not in transpile_names must be excluded");
}

#[test]
fn test_crate_deps_return_type_not_in_transpile_set_excluded() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc get_enemy() -> Enemy:\n    pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names: HashSet<String> = HashSet::new();
    let (src, _errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!src.crate_deps.contains(&"Enemy".to_string()), "Enemy not in transpile_names must be excluded");
}

#[test]
fn test_crate_deps_field_and_method_param_combined() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
        PathBuf::from("tests/fixtures/player.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let source = "extends Node\nvar target: Enemy\nfunc process(p: Player) -> void:\n    pass\n";
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string(), "Player".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(src.crate_deps.contains(&"Enemy".to_string()), "Enemy should be in crate_deps");
    assert!(src.crate_deps.contains(&"Player".to_string()), "Player should be in crate_deps");
    let enemy_count = src.crate_deps.iter().filter(|d| d.as_str() == "Enemy").count();
    let player_count = src.crate_deps.iter().filter(|d| d.as_str() == "Player").count();
    assert_eq!(enemy_count, 1, "Enemy should appear exactly once");
    assert_eq!(player_count, 1, "Player should appear exactly once");
}

#[test]
fn test_crate_deps_param_and_return_same_class_no_duplicate() {
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc round_trip(e: Enemy) -> Enemy:\n    pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(src.crate_deps.contains(&"Enemy".to_string()), "Enemy should be in crate_deps");
    let enemy_count = src.crate_deps.iter().filter(|d| d.as_str() == "Enemy").count();
    assert_eq!(enemy_count, 1, "Enemy should appear exactly once even with param and return type");
}

// ─────────────────────────────────────────────────────────────────────────────
// Cross-crate user class references must generate `use` imports
//
// Real-world issue (coin.gd, bullet.gd, level.gd):
//   The generated Rust references types like `Player` and `Enemy` from sibling
//   crates in cast expressions (`body.cast::<Player>()`, `is_instance_of::<Enemy>()`).
//   Without a `use enemy::Enemy;` / `use player::Player;` statement in the
//   generated file, the types are unresolved at compile time.
//
//   Note: `crate_deps` drives Cargo.toml dependency generation (already tested
//   above).  These tests cover the *source-level* `use` import that must also
//   be emitted so the type is in scope inside the Rust file.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_user_class_field_in_transpile_set_generates_use_import() {
    // `var target: Enemy` where Enemy is in transpile_names must emit
    // `use enemy::Enemy;` (or equivalent) in src.imports.
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nvar target: Enemy\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(
        src.imports.iter().any(|i| i.contains("Enemy")),
        "user class Enemy in transpile_names must generate a use import: {:?}", src.imports
    );
}

#[test]
fn test_user_class_is_check_in_transpile_set_generates_use_import() {
    // `body is Enemy` (generates `body.try_cast::<Enemy>().is_ok()`) must emit
    // a `use enemy::Enemy;` import so the type is in scope.
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc _on_body(body: Node) -> void:\n    if body is Enemy:\n        pass\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(
        src.imports.iter().any(|i| i.contains("Enemy")),
        "user class Enemy used in 'is' check must generate a use import: {:?}", src.imports
    );
}

#[test]
fn test_user_class_as_cast_in_transpile_set_generates_use_import() {
    // `body as Enemy` (generates `body.cast::<Enemy>()`) must emit a use import.
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nfunc _on_body(body: Node) -> void:\n    var e = body as Enemy\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names = HashSet::from(["Enemy".to_string()]);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(!errors.iter().any(|e| e.is_fatal()));
    assert!(
        src.imports.iter().any(|i| i.contains("Enemy")),
        "user class Enemy used in 'as' cast must generate a use import: {:?}", src.imports
    );
}

#[test]
fn test_user_class_not_in_transpile_set_does_not_generate_use_import() {
    // Enemy exists as a user class but is NOT in transpile_names — no use import.
    let config = RegistryConfig::with_sources(vec![
        PathBuf::from("tests/fixtures/enemy.gd"),
    ]);
    let registry = ClassRegistry::build(config).unwrap();
    let (tokens, _) = lex(
        "extends Node\nvar target: Enemy\n",
        PathBuf::from("test.gd"),
    );
    let (ast, _) = parse(&tokens);
    let infer_result = infer(ast, &registry);
    let transpile_names: HashSet<String> = HashSet::new();
    let (src, _errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &transpile_names,
    &std::collections::HashMap::new(),
    );
    assert!(
        !src.imports.iter().any(|i| i.contains("enemy::Enemy")),
        "user class not in transpile_names must not generate a crate use import: {:?}", src.imports
    );
}
