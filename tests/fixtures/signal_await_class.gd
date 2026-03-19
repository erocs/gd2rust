class_name SignalAwaitClass
extends Node

signal done

func wait_for_done() -> void:
    await done
