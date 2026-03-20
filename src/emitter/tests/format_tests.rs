use super::*;

#[test]
fn test_emit_with_format_true_succeeds_when_rustfmt_available() {
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("Player", "pub struct Player {}")];
    let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    config.format = true;
    // format=true is now best-effort and never fails
    let result = emit(sources, config, "4.6.1");
    assert!(result.is_ok(), "emit should succeed regardless of rustfmt availability");
    assert!(dir.path().join("player").join("src").join("lib.rs").exists());
}

#[test]
fn test_emit_format_true_files_exist_even_without_rustfmt() {
    // With best-effort formatting, files are always written regardless of formatter status.
    let dir = tempfile::tempdir().unwrap();
    let sources = vec![make_source("NpcEnemy", "pub struct NpcEnemy {}")];
    let mut config = EmitterConfig::for_test(dir.path().to_path_buf(), "proj");
    config.format = true;
    let result = emit(sources, config, "4.6.1");
    assert!(result.is_ok(), "emit must succeed");
    assert!(dir.path().join("npcenemy").join("src").join("lib.rs").exists());
}
