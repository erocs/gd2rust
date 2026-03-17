# Fixture: a class that references a type that does not exist in any DB or source file.
# Used by pipeline warning tests to verify that Variant fallbacks produce warnings
# (not errors) and that the pipeline still succeeds and writes output.
class_name UnresolvableType
extends Node
var target: SomeUnknownType
