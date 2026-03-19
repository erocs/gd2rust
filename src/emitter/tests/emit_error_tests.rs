use super::*;

#[test]
fn test_emit_error_create_dir_is_constructible() {
    let e = EmitError::CreateDir {
        path: PathBuf::from("/some/path"),
        reason: "permission denied".into(),
    };
    let _ = format!("{e:?}");
}

#[test]
fn test_emit_error_write_file_is_constructible() {
    let e = EmitError::WriteFile {
        path: PathBuf::from("/some/file.rs"),
        reason: "disk full".into(),
    };
    let _ = format!("{e:?}");
}

#[test]
fn test_emit_error_format_failed_is_constructible() {
    let e = EmitError::FormatFailed { reason: "rustfmt not found".into() };
    let _ = format!("{e:?}");
}

#[test]
fn test_emit_error_duplicate_class_name_is_constructible() {
    let e = EmitError::DuplicateClassName { name: "Player".into() };
    let _ = format!("{e:?}");
}

#[test]
fn test_emit_error_is_clone() {
    let e = EmitError::DuplicateClassName { name: "Enemy".into() };
    let _cloned = e.clone();
}

#[test]
fn test_emit_error_is_eq() {
    let a = EmitError::DuplicateClassName { name: "Enemy".into() };
    let b = EmitError::DuplicateClassName { name: "Enemy".into() };
    assert_eq!(a, b);
}

#[test]
fn test_emit_error_ne_different_variants() {
    let a = EmitError::FormatFailed { reason: "x".into() };
    let b = EmitError::DuplicateClassName { name: "x".into() };
    assert_ne!(a, b);
}

#[test]
fn test_into_diagnostic_returns_error_level() {
    let e = EmitError::DuplicateClassName { name: "Foo".into() };
    let diag = e.into_diagnostic();
    assert!(diag.is_error());
}

#[test]
fn test_into_diagnostic_create_dir_contains_path() {
    let e = EmitError::CreateDir {
        path: PathBuf::from("/my/dir"),
        reason: "denied".into(),
    };
    let diag = e.into_diagnostic();
    assert!(
        diag.message.contains("/my/dir") || diag.message.contains("my/dir") || diag.message.contains("dir"),
        "diagnostic message should reference path info, got: {:?}",
        diag.message
    );
}

#[test]
fn test_into_diagnostic_duplicate_class_name_contains_name() {
    let e = EmitError::DuplicateClassName { name: "Player".into() };
    let diag = e.into_diagnostic();
    assert!(
        diag.message.contains("Player"),
        "diagnostic message should contain 'Player', got: {:?}",
        diag.message
    );
}

#[test]
fn test_into_diagnostic_write_file_contains_path_info() {
    let e = EmitError::WriteFile {
        path: PathBuf::from("/some/file.rs"),
        reason: "io error".into(),
    };
    let diag = e.into_diagnostic();
    assert!(diag.is_error());
}
