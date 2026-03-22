class_name NarrowingClass
extends Node

var target: Object

func narrow_by_is(x: Object) -> void:
    if x is Node:
        var name = x.name
        x.queue_free()

func narrow_by_not_null(x: Object) -> void:
    if x != null:
        x.queue_free()

func narrow_in_else(x: Object) -> void:
    if x == null:
        pass
    else:
        x.queue_free()

func narrow_is_not(x: Object) -> void:
    if x is not Node:
        pass
    else:
        var n = x
