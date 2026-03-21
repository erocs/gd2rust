class_name ExportAnnotationsClass
extends Node

@export_group("Combat")
@export var health: float

@export_subgroup("Ranged")
@export var attack_range: float

@export_flags("Fire", "Ice", "Lightning") var resistance: int

@export_multiline var description: String

@export_placeholder("Enter player name") var player_name: String

@export_file var data_path: String

@export_dir var save_dir: String

@export_global_file var config_path: String

@export_global_dir var assets_dir: String
