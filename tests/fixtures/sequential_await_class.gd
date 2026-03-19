class_name SequentialAwaitClass
extends Node

signal first
signal second

func wait_both() -> void:
    await first
    await second
