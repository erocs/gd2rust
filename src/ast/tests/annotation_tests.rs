use super::*;

#[test]
fn test_annotation_export() {
    let a = Annotation::Export;
    assert_eq!(a, Annotation::Export);
    let _ = format!("{a:?}");
}

#[test]
fn test_annotation_export_range_with_step() {
    let a = Annotation::ExportRange { min: 0.0, max: 100.0, step: Some(1.0) };
    if let Annotation::ExportRange { min, max, step } = a {
        assert_eq!(min, 0.0);
        assert_eq!(max, 100.0);
        assert_eq!(step, Some(1.0));
    } else {
        panic!("expected ExportRange");
    }
}

#[test]
fn test_annotation_export_range_without_step() {
    let a = Annotation::ExportRange { min: -10.0, max: 10.0, step: None };
    if let Annotation::ExportRange { step, .. } = a {
        assert!(step.is_none());
    }
}

#[test]
fn test_annotation_export_range_negative_min() {
    let a = Annotation::ExportRange { min: -100.0, max: 0.0, step: Some(0.5) };
    if let Annotation::ExportRange { min, step, .. } = a {
        assert_eq!(min, -100.0);
        assert_eq!(step, Some(0.5));
    }
}

#[test]
fn test_annotation_export_enum_variants() {
    let a = Annotation::ExportEnum {
        variants: vec!["IDLE".to_string(), "RUN".to_string(), "JUMP".to_string()],
    };
    if let Annotation::ExportEnum { variants } = &a {
        assert_eq!(variants.len(), 3);
        assert_eq!(variants[0], "IDLE");
        assert_eq!(variants[2], "JUMP");
    }
}

#[test]
fn test_annotation_export_enum_empty() {
    let a = Annotation::ExportEnum { variants: vec![] };
    if let Annotation::ExportEnum { variants } = &a {
        assert!(variants.is_empty());
    }
}

#[test]
fn test_annotation_tool() {
    let a = Annotation::Tool;
    assert_eq!(a, Annotation::Tool);
}

#[test]
fn test_annotation_on_ready() {
    let a = Annotation::OnReady;
    assert_eq!(a, Annotation::OnReady);
}

#[test]
fn test_annotation_warning_ignore() {
    let a = Annotation::WarningIgnore("return_value_discarded".to_string());
    if let Annotation::WarningIgnore(msg) = &a {
        assert_eq!(msg, "return_value_discarded");
    }
}

#[test]
fn test_annotation_unknown_no_args() {
    let a = Annotation::Unknown { name: "experimental".to_string(), args: vec![] };
    if let Annotation::Unknown { name, args } = &a {
        assert_eq!(name, "experimental");
        assert!(args.is_empty());
    }
}

#[test]
fn test_annotation_unknown_with_args() {
    let a = Annotation::Unknown {
        name: "custom_hint".to_string(),
        args: vec!["arg1".to_string(), "arg2".to_string()],
    };
    if let Annotation::Unknown { args, .. } = &a {
        assert_eq!(args.len(), 2);
        assert_eq!(args[0], "arg1");
    }
}

#[test]
fn test_annotation_debug_clone_eq() {
    let a = Annotation::Export;
    let c = a.clone();
    assert_eq!(a, c);
    let _ = format!("{a:?}");
}

#[test]
fn test_annotation_export_range_debug_clone_eq() {
    let a = Annotation::ExportRange { min: 0.0, max: 1.0, step: None };
    let c = a.clone();
    assert_eq!(a, c);
    let _ = format!("{a:?}");
}
