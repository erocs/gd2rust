use crate::scene_map::SceneMap;

#[test]
fn test_get_class_returns_none_for_unknown_path() {
    let map = SceneMap::from_tscn("[node name=\"Main\" type=\"Node\"]\n");
    assert_eq!(map.get_class("NonExistent"), None);
}

#[test]
fn test_get_class_path_is_case_sensitive() {
    let tscn = concat!(
        "[node name=\"Root\" type=\"Node\"]\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.get_class("Player"), Some("CharacterBody3D"));
    assert_eq!(map.get_class("player"), None);
}

#[test]
fn test_is_empty_true_for_new() {
    let map = SceneMap::new();
    assert!(map.is_empty());
}

#[test]
fn test_is_empty_false_after_parse() {
    let map = SceneMap::from_tscn("[node name=\"Main\" type=\"Node\"]\n");
    assert!(!map.is_empty());
}

#[test]
fn test_len_counts_nodes() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"A\" type=\"Sprite2D\" parent=\".\"]\n",
        "[node name=\"B\" type=\"Label\" parent=\".\"]\n",
    );
    let map = SceneMap::from_tscn(tscn);
    assert_eq!(map.len(), 3);
}
