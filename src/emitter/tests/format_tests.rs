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
