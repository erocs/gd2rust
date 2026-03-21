use super::*;

// ── parse_export_annotations.rs — Phase 8 ────────────────────────────────────
//
// Tests for the new export annotation variants introduced in Phase 8:
//   @export_group("name")     → Annotation::ExportGroup(String)
//   @export_subgroup("name")  → Annotation::ExportSubgroup(String)
//   @export_flags(A, B, C)    → Annotation::ExportFlags(Vec<String>)
//   @export_multiline         → Annotation::ExportMultiline
//   @export_placeholder("t")  → Annotation::ExportPlaceholder(String)
//   @export_file              → Annotation::ExportFile
//   @export_dir               → Annotation::ExportDir
//   @export_global_file       → Annotation::ExportGlobalFile
//   @export_global_dir        → Annotation::ExportGlobalDir
//
// New Annotation variants required (not yet implemented — tests fail to
// compile first).
// ─────────────────────────────────────────────────────────────────────────────

// ── @export_group ─────────────────────────────────────────────────────────────

#[test]
fn test_export_group_annotation_is_export_group() {
    let cv = first_class_var("@export_group(\"Combat\")\n@export var health: float\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportGroup(_))
    });
    assert!(has, "expected ExportGroup annotation; got {:?}", cv.annotations);
}

#[test]
fn test_export_group_annotation_carries_name() {
    let cv = first_class_var("@export_group(\"Combat\")\n@export var health: float\n");
    for ann in &cv.annotations {
        if let Annotation::ExportGroup(name) = ann {
            assert_eq!(name, "Combat", "expected group name \"Combat\", got {name:?}");
            return;
        }
    }
    panic!("ExportGroup annotation not found");
}

// ── @export_subgroup ──────────────────────────────────────────────────────────

#[test]
fn test_export_subgroup_annotation_is_export_subgroup() {
    let cv = first_class_var("@export_subgroup(\"Ranged\")\n@export var damage: float\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportSubgroup(_))
    });
    assert!(has, "expected ExportSubgroup annotation; got {:?}", cv.annotations);
}

#[test]
fn test_export_subgroup_annotation_carries_name() {
    let cv = first_class_var("@export_subgroup(\"Ranged\")\n@export var damage: float\n");
    for ann in &cv.annotations {
        if let Annotation::ExportSubgroup(name) = ann {
            assert_eq!(name, "Ranged");
            return;
        }
    }
    panic!("ExportSubgroup annotation not found");
}

// ── @export_flags ─────────────────────────────────────────────────────────────

#[test]
fn test_export_flags_annotation_is_export_flags() {
    let cv = first_class_var("@export_flags(\"Fire\", \"Ice\", \"Lightning\") var resistance: int\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportFlags(_))
    });
    assert!(has, "expected ExportFlags annotation; got {:?}", cv.annotations);
}

#[test]
fn test_export_flags_annotation_carries_all_variants() {
    let cv = first_class_var("@export_flags(\"Fire\", \"Ice\", \"Lightning\") var resistance: int\n");
    for ann in &cv.annotations {
        if let Annotation::ExportFlags(variants) = ann {
            assert_eq!(variants.len(), 3, "expected 3 flags, got {}", variants.len());
            return;
        }
    }
    panic!("ExportFlags annotation not found");
}

// ── @export_multiline ─────────────────────────────────────────────────────────

#[test]
fn test_export_multiline_annotation_is_export_multiline() {
    let cv = first_class_var("@export_multiline var description: String\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportMultiline)
    });
    assert!(has, "expected ExportMultiline annotation; got {:?}", cv.annotations);
}

// ── @export_placeholder ───────────────────────────────────────────────────────

#[test]
fn test_export_placeholder_annotation_is_export_placeholder() {
    let cv = first_class_var("@export_placeholder(\"Enter name\") var player_name: String\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportPlaceholder(_))
    });
    assert!(has, "expected ExportPlaceholder annotation; got {:?}", cv.annotations);
}

#[test]
fn test_export_placeholder_annotation_carries_text() {
    let cv = first_class_var("@export_placeholder(\"Enter name\") var player_name: String\n");
    for ann in &cv.annotations {
        if let Annotation::ExportPlaceholder(text) = ann {
            assert_eq!(text, "Enter name");
            return;
        }
    }
    panic!("ExportPlaceholder annotation not found");
}

// ── @export_file ──────────────────────────────────────────────────────────────

#[test]
fn test_export_file_annotation_is_export_file() {
    let cv = first_class_var("@export_file var path: String\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportFile)
    });
    assert!(has, "expected ExportFile annotation; got {:?}", cv.annotations);
}

// ── @export_dir ───────────────────────────────────────────────────────────────

#[test]
fn test_export_dir_annotation_is_export_dir() {
    let cv = first_class_var("@export_dir var save_dir: String\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportDir)
    });
    assert!(has, "expected ExportDir annotation; got {:?}", cv.annotations);
}

// ── @export_global_file ───────────────────────────────────────────────────────

#[test]
fn test_export_global_file_annotation_is_export_global_file() {
    let cv = first_class_var("@export_global_file var config_path: String\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportGlobalFile)
    });
    assert!(has, "expected ExportGlobalFile annotation; got {:?}", cv.annotations);
}

// ── @export_global_dir ────────────────────────────────────────────────────────

#[test]
fn test_export_global_dir_annotation_is_export_global_dir() {
    let cv = first_class_var("@export_global_dir var data_dir: String\n");
    let has = cv.annotations.iter().any(|a| {
        matches!(a, Annotation::ExportGlobalDir)
    });
    assert!(has, "expected ExportGlobalDir annotation; got {:?}", cv.annotations);
}
