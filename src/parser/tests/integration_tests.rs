use super::*;

#[test]
fn test_parse_typical_player_script() {
    let source = "\
class_name Player
extends CharacterBody2D

const SPEED: float = 200.0

@export var health: int = 100

signal died

enum State { IDLE, RUN, JUMP }

var current_state: State = State.IDLE

func _ready():\n    pass\n\
func _physics_process(delta: float):\n    pass\n\
func take_damage(amount: int) -> void:\n    health -= amount\n    if health <= 0:\n        emit_signal(\"died\")\n";

    let file = parse_str(source);
    assert_eq!(file.class_name.as_ref().map(|s| s.value.as_str()), Some("Player"));
    assert_eq!(file.extends.as_ref().map(|s| s.value.as_str()), Some("CharacterBody2D"));
    // const, export var, signal, enum, var, _ready, _physics_process, take_damage
    assert!(file.items.len() >= 6);
}

#[test]
fn test_parse_coroutine_function() {
    let source = "\
func async_load(path: String):\n    var res := await ResourceLoader.load_threaded_get(path)\n    return res\n";
    let f = first_func(source);
    assert!(f.is_coroutine);
    assert!(!f.is_virtual);
    assert!(f.virtual_trait.is_none());
    assert!(f.inferred_return_type.is_none());
}

#[test]
fn test_parse_nested_control_flow() {
    let source = "\
func process(items: Array) -> int:\n\
    var total := 0\n\
    for item in items:\n\
        if item > 0:\n\
            total += item\n\
        else:\n\
            continue\n\
    return total\n";
    let f = first_func(source);
    assert_eq!(f.body.len(), 3); // var decl, for, return
}

#[test]
fn test_parse_match_comprehensive() {
    let source = "\
func describe(state: int) -> String:\n\
    match state:\n\
        0:\n\
            return \"zero\"\n\
        1, 2:\n\
            return \"one or two\"\n\
        n when n < 0:\n\
            return \"negative\"\n\
        _:\n\
            return \"other\"\n";
    let f = first_func(source);
    match &f.body[0].kind {
        StmtKind::Match(m) => {
            assert_eq!(m.arms.len(), 4);
            assert!(matches!(m.arms[0].pattern, MatchPattern::Literal(_)));
            assert!(matches!(m.arms[1].pattern, MatchPattern::Alternative(_)));
            assert!(m.arms[2].guard.is_some());
            assert!(matches!(m.arms[3].pattern, MatchPattern::Wildcard));
        }
        _ => panic!("expected Match"),
    }
}
