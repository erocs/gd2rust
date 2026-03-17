# Fixture: a class with a private (non-virtual) helper method.
# Used by pipeline end-to-end tests to verify that _foo() is emitted in a
# plain impl block (not in the #[godot_api] block).
class_name PrivateMethodClass
extends Node

func _my_helper():
    pass
