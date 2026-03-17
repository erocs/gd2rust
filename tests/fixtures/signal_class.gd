# Fixture: a class with a signal declaration.
# Used by pipeline end-to-end tests to verify that #[signal] attribute
# survives the full pipeline and appears in the emitted lib.rs.
class_name SignalClass
extends Node

signal health_changed(old_val: int, new_val: int)
