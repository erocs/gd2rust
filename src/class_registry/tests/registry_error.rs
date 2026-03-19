use super::*;

#[test]
fn test_unknown_base_fields() {
    let err = RegistryError::UnknownBase {
        class_name: "Player".into(),
        base_name: "FakeBase".into(),
        span: None,
    };
    if let RegistryError::UnknownBase { class_name, base_name, span } = &err {
        assert_eq!(class_name, "Player");
        assert_eq!(base_name, "FakeBase");
        assert!(span.is_none());
    } else {
        panic!("wrong variant");
    }
}

#[test]
fn test_db_load_failed_fields() {
    let err = RegistryError::DbLoadFailed {
        path: PathBuf::from("bad.json"),
        reason: "invalid JSON".into(),
    };
    if let RegistryError::DbLoadFailed { path, reason } = &err {
        assert_eq!(path, &PathBuf::from("bad.json"));
        assert!(!reason.is_empty());
    } else {
        panic!("wrong variant");
    }
}

#[test]
fn test_scan_failed_fields() {
    let err = RegistryError::ScanFailed {
        file: PathBuf::from("broken.gd"),
        reason: "permission denied".into(),
    };
    if let RegistryError::ScanFailed { file, reason } = &err {
        assert_eq!(file, &PathBuf::from("broken.gd"));
        assert!(!reason.is_empty());
    } else {
        panic!("wrong variant");
    }
}

#[test]
fn test_registry_error_is_clone() {
    let err = RegistryError::DbLoadFailed {
        path: PathBuf::from("x.json"),
        reason: "err".into(),
    };
    assert_eq!(err, err.clone());
}

#[test]
fn test_registry_error_is_partial_eq() {
    let a = RegistryError::DbLoadFailed { path: PathBuf::from("x.json"), reason: "err".into() };
    let b = a.clone();
    assert_eq!(a, b);
    let c = RegistryError::DbLoadFailed { path: PathBuf::from("y.json"), reason: "err".into() };
    assert_ne!(a, c);
}

#[test]
fn test_registry_error_debug_is_non_empty() {
    let err = RegistryError::UnknownBase {
        class_name: "X".into(),
        base_name: "Y".into(),
        span: None,
    };
    assert!(!format!("{:?}", err).is_empty());
}

#[test]
fn test_unknown_base_into_diagnostic_is_error_level() {
    let err = RegistryError::UnknownBase {
        class_name: "Player".into(),
        base_name: "SomeNonexistentBase".into(),
        span: None,
    };
    let diag = err.into_diagnostic();
    assert!(diag.is_error(), "UnknownBase diagnostic must be Error level");
}

#[test]
fn test_unknown_base_into_diagnostic_message_contains_names() {
    let err = RegistryError::UnknownBase {
        class_name: "Player".into(),
        base_name: "SomeNonexistentBase".into(),
        span: None,
    };
    let diag = err.into_diagnostic();
    assert!(
        diag.message.contains("Player") || diag.message.contains("SomeNonexistentBase"),
        "message should mention the class or base name; got: {}",
        diag.message,
    );
}

#[test]
fn test_db_load_failed_into_diagnostic_message_contains_path() {
    let err = RegistryError::DbLoadFailed {
        path: PathBuf::from("bad_db.json"),
        reason: "invalid JSON".into(),
    };
    let diag = err.into_diagnostic();
    assert!(diag.is_error(), "DbLoadFailed diagnostic must be Error level");
    assert!(
        diag.message.contains("bad_db.json"),
        "message should contain the path; got: {}",
        diag.message,
    );
}
