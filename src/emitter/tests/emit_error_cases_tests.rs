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
