extends Node

## Fixture for Phase 6 assert / breakpoint codegen tests.

var health: int = 100

func validate_health() -> void:
    assert(health >= 0)
    assert(health <= 1000, "health overflow")

func debug_step(x: int) -> int:
    assert(x != 0, "division by zero")
    breakpoint
    return health / x

func conditional_break(enabled: bool) -> void:
    if enabled:
        breakpoint
    assert(true)
