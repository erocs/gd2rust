# Fixture: Timer and AnimationPlayer API usage for Phase 9 coverage tests.
class_name TimerAnimationClass
extends Node

var timer: Timer
var anim_player: AnimationPlayer

func _ready():
	timer = Timer.new()
	add_child(timer)
	anim_player = AnimationPlayer.new()
	add_child(anim_player)

func start_timer(wait: float):
	timer.start(wait)

func stop_timer():
	timer.stop()

func is_timer_done() -> bool:
	return timer.is_stopped()

func play_animation(anim_name: String):
	anim_player.play(anim_name)

func stop_animation():
	anim_player.stop()

func seek_animation(pos: float):
	anim_player.seek(pos)

func is_animating() -> bool:
	return anim_player.is_playing()

func get_current_anim() -> String:
	return anim_player.get_current_animation()
