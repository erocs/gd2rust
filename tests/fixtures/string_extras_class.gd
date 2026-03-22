# Fixture: extended GString method calls for Phase 10 API coverage tests.
class_name StringExtrasClass
extends Node

func test_string_extras():
	var s: String = "Hello, World!"
	var f: float = s.to_float()
	var repeated: String = s.repeat(3)
	var sub: String = s.substr(0, 5)
	var trimmed_pre: String = s.trim_prefix("Hello")
	var trimmed_suf: String = s.trim_suffix("World!")
	var floats: PackedFloat32Array = s.split_floats(",")
	var padded_z: String = s.pad_zeros(5)
	var padded_d: String = s.pad_decimals(2)
