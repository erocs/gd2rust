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
