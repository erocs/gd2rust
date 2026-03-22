# Fixture: JSON singleton usage for Phase 10 API coverage tests.
class_name JsonClass
extends Node

func parse_json(json_str: String):
	var result = JSON.parse(json_str)
	return result

func stringify_data(data) -> String:
	var json_str: String = JSON.stringify(data)
	return json_str
