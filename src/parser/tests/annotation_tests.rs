use super::*;

#[test]
fn test_annotation_export() {
    let cv = first_class_var("@export var speed: float = 200.0\n");
    assert!(cv.annotations.contains(&Annotation::Export));
}

#[test]
fn test_annotation_onready() {
    let cv = first_class_var("@onready var label: Label\n");
    assert!(cv.annotations.contains(&Annotation::OnReady));
}

#[test]
fn test_annotation_tool_on_file() {
    // @tool appears as a file-level annotation; verify it appears in items
    // or that the parser handles it gracefully without error
    let file = parse_str("@tool\nextends Node\n");
    // No items required — just confirm it parses without panic/error
    let _ = file;
}

#[test]
fn test_annotation_export_range() {
    let cv = first_class_var("@export_range(0, 100, 1) var health: float\n");
    let has_range = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportRange { .. })
    });
    assert!(has_range, "expected ExportRange annotation");
}

#[test]
fn test_annotation_export_range_min_max() {
    let cv = first_class_var("@export_range(0.0, 50.0) var speed: float\n");
    for ann in &cv.annotations {
        if let Annotation::ExportRange { min, max, step } = ann {
            assert!((*min - 0.0).abs() < f64::EPSILON);
            assert!((*max - 50.0).abs() < f64::EPSILON);
            assert!(step.is_none());
            return;
        }
    }
    panic!("ExportRange annotation not found");
}

#[test]
fn test_annotation_export_range_with_step() {
    let cv = first_class_var("@export_range(0, 100, 5) var val: int\n");
    for ann in &cv.annotations {
        if let Annotation::ExportRange { min: _, max: _, step } = ann {
            assert!(step.is_some());
            return;
        }
    }
    panic!("ExportRange annotation not found");
}

#[test]
fn test_annotation_export_enum() {
    let cv = first_class_var("@export_enum(\"A\", \"B\", \"C\") var mode: int\n");
    let has_export_enum = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportEnum { variants } if variants.len() == 3)
    });
    assert!(has_export_enum, "expected ExportEnum with 3 variants");
}

#[test]
fn test_annotation_warning_ignore() {
    let cv = first_class_var("@warning_ignore(\"unused_variable\") var _x: int\n");
    let has_wi = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::WarningIgnore(_))
    });
    assert!(has_wi, "expected WarningIgnore annotation");
}

#[test]
fn test_annotation_unknown_stored() {
    // An annotation not in the known set should be stored as Unknown
    let cv = first_class_var("@some_future_annotation var x: int\n");
    let has_unknown = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::Unknown { name, .. } if name == "some_future_annotation")
    });
    assert!(has_unknown, "expected Unknown annotation");
}

#[test]
fn test_multiple_annotations() {
    let cv = first_class_var("@export\n@onready\nvar label: Label\n");
    assert!(cv.annotations.contains(&Annotation::Export));
    assert!(cv.annotations.contains(&Annotation::OnReady));
}
