# Fixture: a class with a coroutine function (uses await).
# Used by pipeline end-to-end tests to verify that #[coroutine] decoration
# survives the full pipeline and appears in the emitted lib.rs.
class_name CoroutineClass
extends Node

func delayed():
    await get_tree().create_timer(1.0).timeout
