extends Node

## Fixture for Phase 6 string-format codegen tests.

var score: int = 0
var player_name: String = "Hero"

func get_score_label() -> String:
    return "Score: %d" % score

func get_greeting() -> String:
    return "Hello, %s!" % player_name

func get_ratio_label(ratio: float) -> String:
    return "Ratio: %f" % ratio

func get_coords_label(x: int, y: int) -> String:
    return "x=%d y=%d" % [x, y]

func get_summary(name: String, pts: int) -> String:
    return "%s has %d points" % [name, pts]

func wrap_index(idx: int, size: int) -> int:
    # Plain integer modulo — must NOT become format!()
    return idx % size
