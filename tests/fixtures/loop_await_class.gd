class_name LoopAwaitClass
extends Node

func wait_all(enemies: Array) -> void:
    for enemy in enemies:
        await enemy.died
