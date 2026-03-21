class_name SlicesClass
extends Node

func slice_both(arr: Array) -> Array:
    return arr[1:3]

func slice_no_start(arr: Array) -> Array:
    return arr[:5]

func slice_no_stop(arr: Array) -> Array:
    return arr[2:]

func slice_variable_bounds(arr: Array, start: int, stop: int) -> Array:
    return arr[start:stop]

func chained_reset():
    var x: int = 0
    var y: int = 0
    x = y = 0
