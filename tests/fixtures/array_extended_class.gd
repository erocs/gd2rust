class_name ArrayExtendedClass
extends Node

func duplicate_array(items: Array) -> Array:
    return items.duplicate()

func find_item(items: Array, what: Variant) -> int:
    return items.find(what)

func count_item(items: Array, what: Variant) -> int:
    return items.count(what)

func insert_at(items: Array, idx: int, val: Variant) -> void:
    items.insert(idx, val)

func remove_at_index(items: Array, idx: int) -> void:
    items.remove_at(idx)

func shuffle_array(items: Array) -> void:
    items.shuffle()

func get_min(items: Array) -> Variant:
    return items.min()

func get_max(items: Array) -> Variant:
    return items.max()
