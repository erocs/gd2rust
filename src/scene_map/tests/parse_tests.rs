use crate::scene_map::SceneMap;

#[test]
fn test_parse_empty_content_gives_empty_map() {
    let map = SceneMap::from_tscn("");
    assert!(map.is_empty());
}

#[test]
fn test_parse_root_node_keyed_by_name() {
    let tscn = "[node name=\"Main\" type=\"Node\"]\n";
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("Main"), Some("Node"));
}

#[test]
fn test_parse_child_of_root_parent_dot() {
    let tscn = concat!(
        "[node name=\"Root\" type=\"Node\"]\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("Player"), Some("CharacterBody3D"));
}

#[test]
fn test_parse_nested_child() {
    let tscn = concat!(
        "[node name=\"Root\" type=\"Node\"]\n",
        "[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("UserInterface/Retry"), Some("Button"));
    assert_eq!(map.get_class("UserInterface"), Some("CanvasLayer"));
}

#[test]
fn test_parse_deep_nesting() {
    let tscn = concat!(
        "[node name=\"Root\" type=\"Node\"]\n",
        "[node name=\"UI\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"HUD\" type=\"Control\" parent=\"UI\"]\n",
        "[node name=\"ScoreLabel\" type=\"Label\" parent=\"UI/HUD\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("UI/HUD/ScoreLabel"), Some("Label"));
}

#[test]
fn test_parse_spawn_path_example() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"SpawnPath\" type=\"Path3D\" parent=\".\"]\n",
        "[node name=\"SpawnLocation\" type=\"PathFollow3D\" parent=\"SpawnPath\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("SpawnPath/SpawnLocation"), Some("PathFollow3D"));
}

#[test]
fn test_parse_ignores_non_node_lines() {
    let tscn = concat!(
        "[gd_scene format=3 uid=\"uid://abc\"]\n",
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("Main"), Some("Node"));
    // Make sure we didn't somehow add ext_resource lines as nodes
    assert_eq!(map.len(), 1);
}

#[test]
fn test_parse_multiple_nodes_at_same_level() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"DirectionalLight3D\" type=\"DirectionalLight3D\" parent=\".\"]\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
        "[node name=\"MobTimer\" type=\"Timer\" parent=\".\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("DirectionalLight3D"), Some("DirectionalLight3D"));
    assert_eq!(map.get_class("Player"), Some("CharacterBody3D"));
    assert_eq!(map.get_class("MobTimer"), Some("Timer"));
}

#[test]
fn test_parse_squash_main_scene() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"DirectionalLight3D\" type=\"DirectionalLight3D\" parent=\".\"]\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
        "[node name=\"SpawnPath\" type=\"Path3D\" parent=\".\"]\n",
        "[node name=\"SpawnLocation\" type=\"PathFollow3D\" parent=\"SpawnPath\"]\n",
        "[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"ScoreLabel\" type=\"Label\" parent=\"UserInterface\"]\n",
        "[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]\n",
        "[node name=\"MobTimer\" type=\"Timer\" parent=\".\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("Player"), Some("CharacterBody3D"));
    assert_eq!(map.get_class("SpawnPath/SpawnLocation"), Some("PathFollow3D"));
    assert_eq!(map.get_class("UserInterface/Retry"), Some("Button"));
    assert_eq!(map.get_class("UserInterface/ScoreLabel"), Some("Label"));
    assert_eq!(map.get_class("MobTimer"), Some("Timer"));
}
