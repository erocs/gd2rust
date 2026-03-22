class_name PlayerStats
extends Resource

var health: int
var speed: float
var player_name: String

func get_health() -> int:
    return health

func take_damage(amount: int) -> void:
    health -= amount

func is_alive() -> bool:
    return health > 0

func reset(max_hp: int) -> void:
    health = max_hp

func get_speed() -> float:
    return speed
