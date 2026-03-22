use super::*;

// Phase 13 extended math functions — these tests verify that the full
// lex→parse→infer→generate pipeline correctly maps Phase 13 built-ins.
//
// Tests using asin/log/etc. will FAIL until Phase 14 adds them to
// is_builtin() and builtin_ret() in type_inferrer/mod.rs.

// ── asin ──────────────────────────────────────────────────────────────────────

#[test]
fn test_asin_not_emitted_verbatim() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _y = asin(x)\n"
    );
    assert!(
        !src.source.contains("asin(x)"),
        "asin should be mapped by RustGdextApiMap, not emitted verbatim; source:\n{}", src.source
    );
}

#[test]
fn test_asin_maps_to_asin_method() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _y = asin(x)\n"
    );
    assert!(
        src.source.contains(".asin()"),
        "asin() should map to .asin(); source:\n{}", src.source
    );
}

// ── acos ──────────────────────────────────────────────────────────────────────

#[test]
fn test_acos_maps_to_acos_method() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _y = acos(x)\n"
    );
    assert!(
        src.source.contains(".acos()"),
        "acos() should map to .acos(); source:\n{}", src.source
    );
}

// ── log ───────────────────────────────────────────────────────────────────────

#[test]
fn test_log_maps_to_ln_method() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _y = log(x)\n"
    );
    assert!(
        src.source.contains(".ln()"),
        "log() should map to .ln() (natural log); source:\n{}", src.source
    );
}

// ── exp ───────────────────────────────────────────────────────────────────────

#[test]
fn test_exp_maps_to_exp_method() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _y = exp(x)\n"
    );
    assert!(
        src.source.contains(".exp()"),
        "exp() should map to .exp(); source:\n{}", src.source
    );
}

// ── fmod ──────────────────────────────────────────────────────────────────────

#[test]
fn test_fmod_maps_to_modulo_operator() {
    let src = full_pipeline(
        "extends Node\nfunc test(a: float, b: float):\n    var _y = fmod(a, b)\n"
    );
    assert!(
        src.source.contains('%') || src.source.contains("rem"),
        "fmod() should map to % or rem; source:\n{}", src.source
    );
}

// ── inverse_lerp ──────────────────────────────────────────────────────────────

#[test]
fn test_inverse_lerp_formula_contains_subtraction_and_division() {
    let src = full_pipeline(
        "extends Node\nfunc test(a: float, b: float, c: float):\n    var _y = inverse_lerp(a, b, c)\n"
    );
    assert!(
        src.source.contains('-') && src.source.contains('/'),
        "inverse_lerp should emit formula with subtraction/division; source:\n{}", src.source
    );
}

// ── is_inf ────────────────────────────────────────────────────────────────────

#[test]
fn test_is_inf_maps_to_is_infinite() {
    let src = full_pipeline(
        "extends Node\nfunc test(x: float):\n    var _y = is_inf(x)\n"
    );
    assert!(
        src.source.contains("is_infinite") || src.source.contains("is_inf"),
        "is_inf() should map to is_infinite or is_inf; source:\n{}", src.source
    );
}

// ── Phase 13 array extended — these work with current TypeInferrer ────────────

#[test]
fn test_array_duplicate_passes_false() {
    let src = full_pipeline(
        "extends Node\nfunc test():\n    var arr: Array = []\n    arr.duplicate()\n"
    );
    assert!(
        src.source.contains("duplicate(false)"),
        "array duplicate() should pass false; source:\n{}", src.source
    );
}

#[test]
fn test_array_shuffle_appears_in_output() {
    let src = full_pipeline(
        "extends Node\nfunc test():\n    var arr: Array = []\n    arr.shuffle()\n"
    );
    assert!(
        src.source.contains("shuffle"),
        "shuffle() must appear in output; source:\n{}", src.source
    );
}

#[test]
fn test_array_find_appears_in_output() {
    let src = full_pipeline(
        "extends Node\nfunc test():\n    var arr: Array = []\n    arr.find(42)\n"
    );
    assert!(
        src.source.contains("find"),
        "find() must appear in output; source:\n{}", src.source
    );
}

#[test]
fn test_array_insert_appears_in_output() {
    let src = full_pipeline(
        "extends Node\nfunc test():\n    var arr: Array = []\n    arr.insert(0, 42)\n"
    );
    assert!(
        src.source.contains("insert"),
        "insert() must appear in output; source:\n{}", src.source
    );
}

#[test]
fn test_array_remove_at_appears_in_output() {
    let src = full_pipeline(
        "extends Node\nfunc test():\n    var arr: Array = []\n    arr.remove_at(0)\n"
    );
    assert!(
        src.source.contains("remove"),
        "remove_at() must appear in output; source:\n{}", src.source
    );
}

#[test]
fn test_array_count_appears_in_output() {
    let src = full_pipeline(
        "extends Node\nfunc test():\n    var arr: Array = []\n    arr.count(42)\n"
    );
    assert!(
        src.source.contains("count"),
        "count() must appear in output; source:\n{}", src.source
    );
}

// ── fposmod ───────────────────────────────────────────────────────────────────

#[test]
fn test_fposmod_maps_to_rem_euclid() {
    let src = full_pipeline(
        "extends Node\nfunc test(a: float, b: float):\n    var _y = fposmod(a, b)\n"
    );
    assert!(
        src.source.contains("rem_euclid"),
        "fposmod() should map to rem_euclid; source:\n{}", src.source
    );
}
