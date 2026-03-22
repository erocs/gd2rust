# Fixture: FileAccess and RegEx usage for Phase 10 API coverage tests.
class_name FileIoClass
extends Node

func write_file(path: String, content: String):
	var file = FileAccess.open(path, FileAccess.WRITE)
	file.store_string(content)
	file.close()

func read_file(path: String) -> String:
	var file = FileAccess.open(path, FileAccess.READ)
	var text: String = file.get_as_text()
	file.close()
	return text

func read_lines(path: String) -> PackedStringArray:
	var lines: PackedStringArray = PackedStringArray()
	var file = FileAccess.open(path, FileAccess.READ)
	while not file.eof_reached():
		var line: String = file.get_line()
		lines.append(line)
	file.close()
	return lines

func regex_search(pattern: String, text: String) -> String:
	var re = RegEx.new()
	re.compile(pattern)
	var found = re.search(text)
	return ""

func regex_replace(pattern: String, text: String, replacement: String) -> String:
	var re = RegEx.new()
	re.compile(pattern)
	return re.sub(text, replacement)
