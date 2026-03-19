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
