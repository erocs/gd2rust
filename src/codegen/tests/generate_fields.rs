use super::*;

#[test]
fn test_export_field_gets_export_attribute() {
    let src = full_pipeline("extends Node\n@export var speed: float = 200.0\n");
    assert!(
        src.source.contains("#[export]"),
        "expected '#[export]' in source:\n{}", src.source
    );
}

#[test]
fn test_export_float_field_maps_to_f64() {
    let src = full_pipeline("extends Node\n@export var speed: float = 200.0\n");
    assert!(
        src.source.contains("speed: f64"),
        "expected 'speed: f64' in source:\n{}", src.source
    );
}

#[test]
fn test_export_int_field_maps_to_i64() {
    let src = full_pipeline("extends Node\n@export var health: int = 100\n");
    assert!(
        src.source.contains("health: i64"),
        "expected 'health: i64' in source:\n{}", src.source
    );
}

#[test]
fn test_export_bool_field_maps_to_bool() {
    let src = full_pipeline("extends Node\n@export var active: bool = true\n");
    assert!(
        src.source.contains("active: bool"),
        "expected 'active: bool' in source:\n{}", src.source
    );
}

#[test]
fn test_onready_field_no_onready_attribute_emitted() {
    // @onready fields do NOT emit #[onready]; instead they use Option<> type
    // and are initialized in fn ready().
    let src = full_pipeline("extends Node\n@onready var label: Node = null\n");
    assert!(
        !src.source.contains("#[onready]"),
        "expected no '#[onready]' attribute for @onready field in source:\n{}", src.source
    );
}

#[test]
fn test_export_range_gets_export_attribute() {
    // @export_range maps to #[export] in the rust_gdext backend
    let src = full_pipeline("extends Node\n@export_range(0.0, 100.0) var speed: float = 50.0\n");
    assert!(
        src.source.contains("#[export]"),
        "expected '#[export]' for @export_range field in source:\n{}", src.source
    );
}

#[test]
fn test_export_enum_gets_export_attribute() {
    // @export_enum maps to #[export] in the rust_gdext backend
    let src = full_pipeline("extends Node\n@export_enum(\"A\", \"B\") var mode: int = 0\n");
    assert!(
        src.source.contains("#[export]"),
        "expected '#[export]' for @export_enum field in source:\n{}", src.source
    );
}

#[test]
fn test_non_annotated_field_present_without_export() {
    let src = full_pipeline("extends Node\nvar speed: float\n");
    assert!(
        src.source.contains("speed: f64"),
        "expected 'speed: f64' in source:\n{}", src.source
    );
    assert!(
        !src.source.contains("#[export]"),
        "expected '#[export]' to be absent from source:\n{}", src.source
    );
}

#[test]
fn test_export_class_field_wraps_in_option_gd() {
    let src = full_pipeline("extends Node\n@export var mob_scene: PackedScene\n");
    assert!(
        src.source.contains("Option<Gd<PackedScene>>"),
        "@export class field must use Option<Gd<T>>; got:\n{}", src.source
    );
}

#[test]
fn test_export_class_field_init_is_none() {
    let src = full_pipeline("extends Node\n@export var mob_scene: PackedScene\n");
    assert!(
        src.source.contains("mob_scene: None"),
        "@export class field init must be None; got:\n{}", src.source
    );
}
