# Fixture: a class with a static function.
# Used by pipeline end-to-end tests to verify that a static func is emitted
# as an associated function (no self parameter) in the output lib.rs.
class_name StaticFuncClass
extends Node

static func create() -> Node:
    return Node.new()
