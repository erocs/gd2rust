class_name CharacterBodyClass
extends CharacterBody2D

const SPEED: float = 300.0
const JUMP_VELOCITY: float = -400.0
const GRAVITY: float = 980.0

func _physics_process(delta: float) -> void:
    if not is_on_floor():
        velocity.y += GRAVITY * delta

    if Input.is_action_just_pressed("ui_accept") and is_on_floor():
        velocity.y = JUMP_VELOCITY

    var direction = Input.get_axis("ui_left", "ui_right")
    if direction != 0.0:
        velocity.x = direction * SPEED
    else:
        velocity.x = move_toward(velocity.x, 0.0, SPEED)

    move_and_slide()

func try_move_and_collide(motion: Vector2) -> void:
    var col = move_and_collide(motion)
    if col != null:
        var normal = get_floor_normal()
        apply_floor_snap()

func check_walls() -> bool:
    if is_on_wall():
        var wall_normal = get_wall_normal()
        return true
    if is_on_ceiling():
        return true
    return false

func count_slide_collisions() -> int:
    return get_slide_collision_count()

func last_collision() -> KinematicCollision2D:
    return get_last_slide_collision()
