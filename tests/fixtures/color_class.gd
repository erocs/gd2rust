class_name ColorClass
extends Node

var bg_color: Color = Color(1, 0, 0, 1)

func blend(other: Color) -> Color:
	return bg_color.lerp(other, 0.5)

func dim() -> Color:
	return bg_color.darkened(0.3)

func brighten() -> Color:
	return bg_color.lightened(0.3)

func invert_color() -> Color:
	return bg_color.inverted()

func get_html() -> String:
	return bg_color.to_html(true)
