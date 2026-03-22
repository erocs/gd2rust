# Fixture: resource load/preload calls for Phase 10 API coverage tests.
class_name ResourceLoadClass
extends Node

func load_texture() -> Resource:
	var tex = load("res://assets/player.png")
	return tex

func load_script() -> Resource:
	var scr = load("res://scripts/enemy.gd")
	return scr
