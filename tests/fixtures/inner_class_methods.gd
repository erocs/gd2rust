extends Node
class_name OuterClass

class Pickup extends Resource:
    var item_name: String
    var value: int

    func get_display_name() -> String:
        return item_name

    func apply_multiplier(factor: int) -> int:
        return value * factor

class Walker extends Node:
    var speed: float

    func move(delta: float) -> void:
        pass

    func _ready() -> void:
        speed = 5.0
