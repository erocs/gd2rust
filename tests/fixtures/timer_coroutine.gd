class_name TimerCoroutine
extends Node

func delayed() -> void:
    await get_tree().create_timer(1.0).timeout
