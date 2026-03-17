# Fixture: comprehensive class covering common Phase 1 GDScript constructs.
class_name Player
extends CharacterBody2D

const MAX_SPEED: int = 300
enum State { IDLE, RUNNING, JUMPING }

var health: int = 100
var speed: float = 200.0

func _ready():
	health = MAX_SPEED

func _physics_process(delta: float):
	pass

func take_damage(amount: int) -> void:
	health -= amount

func get_health() -> int:
	return health
