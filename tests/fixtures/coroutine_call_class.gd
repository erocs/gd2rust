class_name CoroutineCallClass
extends Node

func run() -> void:
    await do_thing()

func do_thing() -> void:
    await get_tree().create_timer(1.0).timeout
