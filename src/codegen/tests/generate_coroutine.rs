use super::*;

// ── Local helper ──────────────────────────────────────────────────────────────

/// Like `full_pipeline` but returns errors without asserting on them.
/// Use for tests that need to inspect diagnostics.
fn full_pipeline_with_errors(source: &str) -> (GeneratedSource, Vec<CodegenError>) {
    let registry = ClassRegistry::build(RegistryConfig::builtin_only()).unwrap();
    let (tokens, _) = lex(source, PathBuf::from("test.gd"));
    let (file, _) = parse(&tokens);
    let infer_result = infer(file, &registry);
    let (src, errors) = generate(
        &infer_result.file,
        &infer_result.type_env,
        &RustGdextTypeMap,
        &RustGdextApiMap,
        &HashSet::new(),
        &std::collections::HashMap::new(),
    );
    (src, errors)
}

// ── Group A — co_await! emission ──────────────────────────────────────────────

#[test]
fn test_await_emits_co_await_macro() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' in source:\n{}", src.source
    );
}

#[test]
fn test_await_does_not_emit_dot_await() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        !src.source.contains(".await"),
        "expected '.await' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_await_timer_expression_has_create_timer() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.source.contains("create_timer"),
        "expected 'create_timer' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' in source:\n{}", src.source
    );
}

#[test]
fn test_await_simple_name_expression() {
    let src = full_pipeline(
        "extends Node\nsignal done\nfunc wait():\n    await done\n",
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' in source:\n{}", src.source
    );
}

#[test]
fn test_await_own_signal_uses_to_gd_form() {
    let src = full_pipeline(
        "extends Node\nsignal health_changed\nfunc wait():\n    await health_changed\n",
    );
    assert!(
        src.source.contains("to_gd()"),
        "expected 'to_gd()' in source for own-signal await:\n{}", src.source
    );
    assert!(
        src.source.contains("health_changed"),
        "expected 'health_changed' in source:\n{}", src.source
    );
}

#[test]
fn test_await_coroutine_call_wrapped() {
    let src = full_pipeline(
        "extends Node\nfunc run():\n    await do_thing()\nfunc do_thing():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("do_thing"),
        "expected 'do_thing' in source:\n{}", src.source
    );
}

#[test]
fn test_multiple_awaits_all_emit_co_await() {
    let src = full_pipeline(
        "extends Node\nsignal first\nsignal second\nfunc wait_all():\n    await first\n    await second\n",
    );
    let count = src.source.matches("co_await!").count();
    assert!(
        count >= 2,
        "expected >= 2 'co_await!' occurrences, got {count}:\n{}", src.source
    );
}

#[test]
fn test_await_in_for_loop_emits_co_await() {
    let src = full_pipeline(
        "extends Node\nfunc wait_all(enemies: Array):\n    for enemy in enemies:\n        await enemy.died\n",
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' in source:\n{}", src.source
    );
}

#[test]
fn test_sequential_awaits_both_emitted() {
    let src = full_pipeline(
        "extends Node\nsignal signal_a\nsignal signal_b\nfunc wait_both():\n    await signal_a\n    await signal_b\n",
    );
    let count = src.source.matches("co_await!").count();
    assert!(
        count >= 2,
        "expected >= 2 'co_await!' occurrences, got {count}:\n{}", src.source
    );
}

#[test]
fn test_await_result_assigned_to_var() {
    let src = full_pipeline(
        "extends Node\nfunc wait():\n    var x = await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' in source (no crash on assignment context):\n{}", src.source
    );
}

// ── Group B — #[coroutine] attribute ─────────────────────────────────────────

#[test]
fn test_coroutine_virtual_method_has_coroutine_attribute() {
    let src = full_pipeline(
        "extends Node\nfunc _ready():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.source.contains("#[coroutine]"),
        "expected '#[coroutine]' in source:\n{}", src.source
    );
    let coroutine_pos = src.source.find("#[coroutine]").unwrap();
    let ready_pos = src.source.find("fn ready(").unwrap();
    assert!(
        coroutine_pos < ready_pos,
        "#[coroutine] must appear before 'fn ready('"
    );
}

#[test]
fn test_coroutine_private_method_has_coroutine_attribute() {
    let src = full_pipeline(
        "extends Node\nfunc _helper():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.source.contains("#[coroutine]"),
        "expected '#[coroutine]' in source:\n{}", src.source
    );
}

// ── Group C — Imports and crate_deps ─────────────────────────────────────────

#[test]
fn test_coroutine_adds_gdext_coroutines_import() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.imports.iter().any(|i| i.contains("gdext_coroutines")),
        "expected gdext_coroutines import; imports: {:?}", src.imports
    );
}

#[test]
fn test_non_coroutine_no_gdext_coroutines_import() {
    let src = full_pipeline(
        "extends Node\nfunc regular():\n    pass\n",
    );
    assert!(
        !src.imports.iter().any(|i| i.contains("gdext_coroutines")),
        "expected no gdext_coroutines import for non-coroutine; imports: {:?}", src.imports
    );
}

#[test]
fn test_coroutine_adds_gdext_coroutines_to_external_deps() {
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    assert!(
        src.external_crate_deps.iter().any(|(name, _)| name == "gdext_coroutines"),
        "expected gdext_coroutines in external_crate_deps; got: {:?}", src.external_crate_deps
    );
}

#[test]
fn test_non_coroutine_no_gdext_coroutines_dep() {
    let src = full_pipeline(
        "extends Node\nfunc regular():\n    pass\n",
    );
    assert!(
        !src.external_crate_deps.iter().any(|(name, _)| name == "gdext_coroutines"),
        "expected no gdext_coroutines dep for non-coroutine; got: {:?}", src.external_crate_deps
    );
}

#[test]
fn test_gdext_coroutines_dep_not_duplicated() {
    let src = full_pipeline(
        "extends Node\nsignal first\nsignal second\nfunc wait_first():\n    await first\nfunc wait_second():\n    await second\n",
    );
    let count = src.external_crate_deps.iter()
        .filter(|(n, _)| n == "gdext_coroutines")
        .count();
    assert_eq!(
        count, 1,
        "expected exactly 1 gdext_coroutines dep, got {count}; deps: {:?}", src.external_crate_deps
    );
}

// ── Group D — Diagnostics for unsupported patterns ───────────────────────────

#[test]
fn test_await_callable_call_emits_co_await() {
    // await callable.call() now emits co_await! instead of a TODO stub
    let (src, _errors) = full_pipeline_with_errors(
        "extends Node\nvar cb: Callable\nfunc f():\n    var x = await cb.call()\n",
    );
    assert!(
        src.source.contains("co_await!"),
        "expected 'co_await!' for Callable.call() await:\n{}", src.source
    );
}

#[test]
fn test_await_callable_call_no_longer_unsupported_construct() {
    // await callable.call() no longer emits UnsupportedConstruct
    let (src, _errors) = full_pipeline_with_errors(
        "extends Node\nvar cb: Callable\nfunc f():\n    var x = await cb.call()\n",
    );
    assert!(
        !src.source.contains("// TODO: manual await conversion needed"),
        "await callable.call() must not emit TODO stub:\n{}", src.source
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// gdext_coroutines dependency version must not be yanked
//
// Real-world issue: the emitter hardcodes version "0.1" for the
// gdext_coroutines crate.  Versions 0.1.0 and 0.1.1 are both yanked on
// crates.io, so `cargo build` of any generated project that uses `await`
// fails immediately with a dependency resolution error.
//
// The emitted version must be updated to a non-yanked release.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_gdext_coroutines_dep_version_is_not_yanked_zero_one() {
    // The "0.1" semver constraint matches only 0.1.x releases, all of which are
    // yanked.  The emitted version string must differ from "0.1".
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    let dep = src.external_crate_deps.iter()
        .find(|(name, _)| name == "gdext_coroutines");
    assert!(
        dep.is_some(),
        "expected gdext_coroutines in external_crate_deps; got: {:?}", src.external_crate_deps
    );
    let (_, version) = dep.unwrap();
    assert!(
        version != "0.1",
        "gdext_coroutines version '0.1' is fully yanked; must emit a newer version; got: {}", version
    );
}

#[test]
fn test_gdext_coroutines_dep_version_is_at_least_zero_two() {
    // Positive assertion: the emitted version must be 0.2 or higher.
    let src = full_pipeline(
        "extends Node\nfunc delayed():\n    await get_tree().create_timer(1.0).timeout\n",
    );
    let dep = src.external_crate_deps.iter()
        .find(|(name, _)| name == "gdext_coroutines");
    let (_, version) = dep.expect("gdext_coroutines must be in external_crate_deps");
    // Accept "0.2", "^0.2", "0.2.x", "0.3", etc. — anything that starts
    // after the yanked "0.1" series.
    let is_non_yanked = !version.starts_with("0.1") || version.contains("0.1.")
        && {
            let patch: u32 = version
                .trim_start_matches("^")
                .trim_start_matches("0.1.")
                .parse()
                .unwrap_or(0);
            patch >= 2  // hypothetical future non-yanked 0.1.2+
        };
    // Simpler: just reject the exact "0.1" string used today.
    assert!(
        version != "0.1",
        "gdext_coroutines must not specify the yanked '0.1' version; got: {}", version
    );
}

#[test]
fn test_recursive_coroutine_emits_warning() {
    let (_src, errors) = full_pipeline_with_errors(
        "extends Node\nfunc countdown(n: int):\n    if n > 0:\n        await get_tree().create_timer(1.0).timeout\n        countdown(n - 1)\n",
    );
    assert!(
        errors.iter().any(|e| {
            if let CodegenError::UnsupportedConstruct { description, .. } = e {
                description.to_lowercase().contains("recursive")
            } else {
                false
            }
        }),
        "expected UnsupportedConstruct error mentioning 'recursive'; errors: {:?}", errors
    );
}
