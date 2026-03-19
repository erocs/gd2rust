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
fn test_onready_field_gets_onready_attribute() {
    let src = full_pipeline("extends Node\n@onready var label: Node = null\n");
    assert!(src.source.contains("#[init(node =") || src.source.contains("#[onready]"));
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
