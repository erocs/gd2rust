# Fixture: Tween API usage for Phase 9 coverage tests.
class_name TweenClass
extends Node

func tween_alpha(target: Node, duration: float):
	var tween = create_tween()
	tween.tween_property(target, "modulate:a", 0.0, duration)
	tween.set_trans(Tween.TRANS_LINEAR)
	tween.set_ease(Tween.EASE_IN)

func parallel_tween(target: Node):
	var tween = create_tween()
	tween.set_parallel()
	tween.tween_property(target, "position:x", 100.0, 1.0)
	tween.tween_property(target, "position:y", 50.0, 1.0)

func method_tween(callback: Callable, from_val: float, to_val: float, dur: float):
	var tween = create_tween()
	tween.tween_method(callback, from_val, to_val, dur)

func kill_tween(tween: Tween):
	tween.kill()
