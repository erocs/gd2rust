class_name CallableClass
extends Node

var on_complete: Callable
var handlers: Array = []

func setup(callback: Callable) -> void:
    on_complete = callback

func fire() -> void:
    if on_complete.is_valid():
        on_complete.call()

func fire_with_arg(value: int) -> void:
    if on_complete.is_valid():
        on_complete.call(value)

func bind_callback(base_cb: Callable, extra: int) -> Callable:
    return base_cb.bind(extra)

func unbind_first(cb: Callable) -> Callable:
    return cb.unbind(1)

func defer_call(cb: Callable) -> void:
    cb.call_deferred()

func register(cb: Callable) -> void:
    handlers.append(cb)

func dispatch_all() -> void:
    for h in handlers:
        if h.is_valid():
            h.call()
