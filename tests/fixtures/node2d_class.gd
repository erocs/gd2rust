class_name Node2DClass
extends Node2D

var speed: float = 200.0
var target: Vector2 = Vector2.ZERO

func _physics_process(delta: float) -> void:
    var pos = get_position()
    var rot = get_rotation()
    var sc = get_scale()
    var gpos = get_global_position()
    set_global_position(target)

func move_to(dest: Vector2) -> void:
    set_position(dest)
    look_at(dest)

func scale_up(factor: float) -> void:
    set_scale(get_scale() * factor)

func apply_rotation(angle: float) -> void:
    rotate(angle)

func offset(delta: Vector2) -> void:
    translate(delta)

func world_to_local(world_pos: Vector2) -> Vector2:
    return to_local(world_pos)

func local_to_world(local_pos: Vector2) -> Vector2:
    return to_global(local_pos)

func get_info() -> String:
    var pos = get_position()
    var rot = get_rotation()
    return "pos=%s rot=%s" % [pos, rot]
