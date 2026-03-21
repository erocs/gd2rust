# Fixture: packed array method calls for Phase 9 API coverage tests.
class_name PackedArraysClass
extends Node

var bytes: PackedByteArray = PackedByteArray()
var ints: PackedInt32Array = PackedInt32Array()
var strings: PackedStringArray = PackedStringArray()
var vectors: PackedVector3Array = PackedVector3Array()
var colors: PackedColorArray = PackedColorArray()

func test_packed_byte_common():
	bytes.append(42)
	bytes.push_back(100)
	var last = bytes.pop_back()
	var sz = bytes.size()
	var empty = bytes.is_empty()
	var has_val = bytes.has(42)
	bytes.sort()
	bytes.reverse()
	bytes.clear()

func test_packed_byte_extras():
	var text = bytes.get_string_from_utf8()
	var compressed = bytes.compress(0)
	var decompressed = bytes.decompress(1024, 0)

func test_packed_int():
	ints.append(1)
	ints.push_back(2)
	var sz = ints.size()
	var empty = ints.is_empty()
	ints.sort()
	ints.clear()

func test_packed_string():
	strings.append("hello")
	strings.push_back("world")
	var sz = strings.size()
	strings.sort()
	strings.reverse()
	strings.clear()

func test_packed_vector3():
	vectors.append(Vector3(1, 2, 3))
	var sz = vectors.size()
	vectors.reverse()
	vectors.clear()

func test_packed_color():
	colors.append(Color(1, 0, 0, 1))
	var empty = colors.is_empty()
	colors.clear()
