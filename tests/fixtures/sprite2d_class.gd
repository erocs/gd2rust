class_name Sprite2DClass
extends Sprite2D

func setup(tex: Texture2D) -> void:
	set_texture(tex)
	set_frame(0)

func get_info() -> bool:
	return get_flip_h()

func toggle_flip() -> void:
	set_flip_h(not get_flip_h())
	set_flip_v(not get_flip_v())

func reset() -> void:
	set_flip_h(false)
	set_flip_v(false)
