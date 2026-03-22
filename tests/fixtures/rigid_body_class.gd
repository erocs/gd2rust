class_name RigidBodyClass
extends RigidBody2D

const MAX_SPEED: float = 500.0

func _ready() -> void:
    set_linear_velocity(Vector2(MAX_SPEED, 0.0))
    set_gravity_scale(1.0)

func push(impulse: Vector2) -> void:
    apply_central_impulse(impulse)

func push_at(impulse: Vector2, position: Vector2) -> void:
    apply_impulse(impulse, position)

func push_force(force: Vector2) -> void:
    apply_central_force(force)

func push_force_at(force: Vector2, position: Vector2) -> void:
    apply_force(force, position)

func spin(torque: float) -> void:
    apply_torque(torque)

func spin_impulse(torque: float) -> void:
    apply_torque_impulse(torque)

func get_velocity() -> Vector2:
    return get_linear_velocity()

func get_spin() -> float:
    return get_angular_velocity()

func set_velocity(v: Vector2) -> void:
    set_linear_velocity(v)

func set_spin(omega: float) -> void:
    set_angular_velocity(omega)

func scale_gravity(factor: float) -> void:
    set_gravity_scale(factor)

func get_gravity() -> float:
    return get_gravity_scale()
