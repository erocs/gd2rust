class_name AudioPlayerClass
extends AudioStreamPlayer2D

var base_volume: float = 0.0
var base_pitch: float = 1.0

func play_sfx() -> void:
    play()

func stop_sfx() -> void:
    stop()

func is_active() -> bool:
    return is_playing()

func set_db(db: float) -> void:
    set_volume_db(db)

func get_db() -> float:
    return get_volume_db()

func set_pitch(scale: float) -> void:
    set_pitch_scale(scale)

func reset() -> void:
    stop()
    set_volume_db(base_volume)
    set_pitch_scale(base_pitch)
