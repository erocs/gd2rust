use super::*;

#[test]
fn test_onready_with_dollar_default_does_not_generate_init() {
    // @onready fields must NOT be initialised inside fn init() — that would
    // reference `self.base()` which is unavailable during construction.
    // The only assignment must happen inside fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var node: Node = $MyNode\n"
    );
    assert!(
        !src.source.contains("fn init("),
        "expected no 'fn init(' when only onready fields have defaults:\n{}", src.source
    );
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' for onready initialisation:\n{}", src.source
    );
}

#[test]
fn test_onready_field_type_is_option_gd() {
    // Phase 3: @onready vars must be emitted as Option<Gd<T>>, not Gd<T>.
    let src = full_pipeline("extends Node\nclass_name Demo\n@onready var label: Label\n");
    assert!(
        src.source.contains("Option<Gd<Label>>"),
        "expected 'Option<Gd<Label>>' as field type; got:\n{}", src.source
    );
}

#[test]
fn test_onready_field_has_no_onready_attribute() {
    // Phase 3: #[onready] must NOT be emitted on the struct field.
    // The assignment happens in fn ready() instead.
    let src = full_pipeline("extends Node\nclass_name Demo\n@onready var label: Label\n");
    assert!(
        !src.source.contains("#[onready]"),
        "expected no '#[onready]' attribute on field; got:\n{}", src.source
    );
}

#[test]
fn test_onready_with_dollar_default_assigns_in_ready() {
    // @onready var n: Node = $MyNode must assign self.n in fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var node: Node = $MyNode\n"
    );
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("self.node"),
        "expected 'self.node' assignment in fn ready:\n{}", src.source
    );
}

#[test]
fn test_onready_without_default_path_assigns_none_or_default() {
    // @onready var n: Node (no $path default) must assign None or Default::default()
    // for the field inside fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var node: Node\n"
    );
    assert!(
        src.source.contains("fn ready("),
        "expected 'fn ready(' in source:\n{}", src.source
    );
    assert!(
        src.source.contains("self.node = None") || src.source.contains("self.node = Default::default()"),
        "expected 'self.node = None' or 'self.node = Default::default()' in fn ready:\n{}", src.source
    );
}

#[test]
fn test_onready_ready_method_created_when_absent() {
    // A class with only @onready fields and no explicit _ready() must have
    // fn ready() synthesised by codegen.
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var hp_bar: Node\n"
    );
    assert!(
        src.source.contains("fn ready("),
        "expected synthesised 'fn ready(' in source:\n{}", src.source
    );
}

#[test]
fn test_onready_prepended_to_existing_ready() {
    // If the class already declares func _ready(), the @onready assignments must
    // be prepended to that method body — not create a second fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var hp_bar: Node\nfunc _ready():\n    pass\n"
    );
    let ready_count = src.source.matches("fn ready(").count();
    assert_eq!(
        ready_count, 1,
        "expected exactly one fn ready(), got {}:\n{}", ready_count, src.source
    );
    assert!(
        src.source.contains("self.hp_bar"),
        "expected 'self.hp_bar' assignment inside fn ready:\n{}", src.source
    );
}

#[test]
fn test_multiple_onready_fields_all_assigned() {
    // Every @onready field must get its own assignment in fn ready().
    let src = full_pipeline(
        "extends Node\nclass_name Demo\n@onready var label: Label\n@onready var timer: Timer\n"
    );
    assert!(
        src.source.contains("self.label"),
        "expected 'self.label' assignment in fn ready:\n{}", src.source
    );
    assert!(
        src.source.contains("self.timer"),
        "expected 'self.timer' assignment in fn ready:\n{}", src.source
    );
}
