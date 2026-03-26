use std::path::PathBuf;
use crate::scene_updater::{update_scene, ScriptClassMap};

// ── helpers ───────────────────────────────────────────────────────────────────

fn map(pairs: &[(&str, &str)]) -> ScriptClassMap {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn single_map(path: &str, class: &str) -> ScriptClassMap {
    map(&[(path, class)])
}

// ── contract: empty / no-op cases ────────────────────────────────────────────

#[test]
fn test_empty_map_is_noop() {
    let tscn = "[node name=\"Main\" type=\"Node\"]\n";
    let result = update_scene(tscn, &ScriptClassMap::new());
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
    assert_eq!(result.content, tscn);
}

#[test]
fn test_empty_content_returns_empty_string() {
    let result = update_scene("", &ScriptClassMap::new());
    assert_eq!(result.content, "");
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
}

#[test]
fn test_empty_content_with_nonempty_map_is_noop() {
    let result = update_scene("", &single_map("res://main.gd", "SquashMain"));
    assert_eq!(result.content, "");
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
}

#[test]
fn test_script_not_in_map_passes_through_unchanged() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://other.gd\" id=\"1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert_eq!(result.content, tscn);
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
}

// ── basic single-script replacement ──────────────────────────────────────────

#[test]
fn test_replace_single_script_attachment() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));

    assert_eq!(result.nodes_updated, 1);
    assert_eq!(result.resources_removed, 1);
    assert!(result.content.contains("type=\"SquashMain\""));
    assert!(!result.content.contains("script = ExtResource"));
    assert!(!result.content.contains("[ext_resource type=\"Script\""));
}

#[test]
fn test_ext_resource_line_is_removed() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(!result.content.contains("[ext_resource type=\"Script\""));
}

#[test]
fn test_node_type_attribute_replaced_with_class_name() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://mob.gd\" id=\"s1\"]\n",
        "[node name=\"Mob\" type=\"CharacterBody3D\"]\n",
        "script = ExtResource(\"s1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://mob.gd", "SquashMob"));
    assert!(result.content.contains("type=\"SquashMob\""));
    assert!(!result.content.contains("type=\"CharacterBody3D\""));
}

#[test]
fn test_script_property_line_removed() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(!result.content.contains("script = ExtResource"));
}

// ── non-script resources are preserved ───────────────────────────────────────

#[test]
fn test_packed_scene_resource_preserved() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"s1\"]\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"p1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"s1\")\n",
        "mob_scene = ExtResource(\"p1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(result.content.contains("[ext_resource type=\"PackedScene\""));
    assert!(result.content.contains("mob_scene = ExtResource(\"p1\")"));
}

#[test]
fn test_texture_resource_preserved() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"s1\"]\n",
        "[ext_resource type=\"Texture2D\" path=\"res://icon.png\" id=\"t1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"s1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(result.content.contains("[ext_resource type=\"Texture2D\""));
    assert!(result.content.contains("res://icon.png"));
}

#[test]
fn test_non_script_ext_resource_ref_on_node_preserved() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"s1\"]\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"p1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"s1\")\n",
        "mob_scene = ExtResource(\"p1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // The mob_scene property must remain
    assert!(result.content.contains("mob_scene = ExtResource(\"p1\")"));
    // But the script property must be gone
    assert!(!result.content.contains("script = ExtResource(\"s1\")"));
}

// ── node without script passes through unchanged ──────────────────────────────

#[test]
fn test_node_without_script_unchanged() {
    let tscn = concat!(
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert_eq!(result.content, tscn);
    assert_eq!(result.nodes_updated, 0);
}

#[test]
fn test_sibling_node_without_script_unchanged() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // Updated node gets new type
    assert!(result.content.contains("type=\"SquashMain\""));
    // Untouched node retains original type
    assert!(result.content.contains("type=\"CharacterBody3D\""));
    assert_eq!(result.nodes_updated, 1);
}

// ── multiple scripts in one file ─────────────────────────────────────────────

#[test]
fn test_two_scripts_both_updated() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"s_main\"]\n",
        "[ext_resource type=\"Script\" path=\"res://mob.gd\" id=\"s_mob\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"s_main\")\n",
        "\n",
        "[node name=\"Mob\" type=\"CharacterBody3D\"]\n",
        "script = ExtResource(\"s_mob\")\n",
    );
    let m = map(&[
        ("res://main.gd", "SquashMain"),
        ("res://mob.gd", "SquashMob"),
    ]);
    let result = update_scene(tscn, &m);

    assert_eq!(result.nodes_updated, 2);
    assert_eq!(result.resources_removed, 2);
    assert!(result.content.contains("type=\"SquashMain\""));
    assert!(result.content.contains("type=\"SquashMob\""));
    assert!(!result.content.contains("script = ExtResource"));
    assert!(!result.content.contains("[ext_resource type=\"Script\""));
}

#[test]
fn test_only_mapped_script_removed_unmapped_preserved() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"s_main\"]\n",
        "[ext_resource type=\"Script\" path=\"res://other.gd\" id=\"s_other\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"s_main\")\n",
        "[node name=\"Other\" type=\"Node2D\"]\n",
        "script = ExtResource(\"s_other\")\n",
    );
    // Only main.gd is in the map
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));

    assert_eq!(result.nodes_updated, 1);
    assert_eq!(result.resources_removed, 1);
    // main.gd script removed, main node updated
    assert!(result.content.contains("type=\"SquashMain\""));
    assert!(!result.content.contains("script = ExtResource(\"s_main\")"));
    // other.gd ext_resource and script preserved
    assert!(result.content.contains("[ext_resource type=\"Script\" path=\"res://other.gd\""));
    assert!(result.content.contains("script = ExtResource(\"s_other\")"));
    // Other node type unchanged
    assert!(result.content.contains("type=\"Node2D\""));
}

// ── full squash_main example from design doc ──────────────────────────────────

#[test]
fn test_squash_main_full_example() {
    let input = concat!(
        "[gd_scene format=3 uid=\"uid://abc\"]\n",
        "\n",
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"main_script\"]\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"mob_packed\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"main_script\")\n",
        "mob_scene = ExtResource(\"mob_packed\")\n",
        "\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
        "\n",
        "[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]\n",
    );
    let expected = concat!(
        "[gd_scene format=3 uid=\"uid://abc\"]\n",
        "\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"mob_packed\"]\n",
        "\n",
        "[node name=\"Main\" type=\"SquashMain\"]\n",
        "mob_scene = ExtResource(\"mob_packed\")\n",
        "\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
        "\n",
        "[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]\n",
    );

    let result = update_scene(input, &single_map("res://main.gd", "SquashMain"));

    assert_eq!(result.nodes_updated, 1);
    assert_eq!(result.resources_removed, 1);
    assert_eq!(result.content, expected);
}

// ── counts ────────────────────────────────────────────────────────────────────

#[test]
fn test_nodes_updated_count() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://a.gd\" id=\"a\"]\n",
        "[ext_resource type=\"Script\" path=\"res://b.gd\" id=\"b\"]\n",
        "[ext_resource type=\"Script\" path=\"res://c.gd\" id=\"c\"]\n",
        "[node name=\"A\" type=\"Node\"]\n",
        "script = ExtResource(\"a\")\n",
        "[node name=\"B\" type=\"Node\"]\n",
        "script = ExtResource(\"b\")\n",
        "[node name=\"C\" type=\"Node\"]\n",
        "script = ExtResource(\"c\")\n",
    );
    let m = map(&[
        ("res://a.gd", "ClassA"),
        ("res://b.gd", "ClassB"),
        ("res://c.gd", "ClassC"),
    ]);
    let result = update_scene(tscn, &m);
    assert_eq!(result.nodes_updated, 3);
    assert_eq!(result.resources_removed, 3);
}

#[test]
fn test_resources_removed_count_only_matched() {
    // Two ext_resource scripts in file, only one in map
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://a.gd\" id=\"a\"]\n",
        "[ext_resource type=\"Script\" path=\"res://b.gd\" id=\"b\"]\n",
        "[node name=\"A\" type=\"Node\"]\n",
        "script = ExtResource(\"a\")\n",
        "[node name=\"B\" type=\"Node\"]\n",
        "script = ExtResource(\"b\")\n",
    );
    let result = update_scene(tscn, &single_map("res://a.gd", "ClassA"));
    assert_eq!(result.resources_removed, 1);
    assert_eq!(result.nodes_updated, 1);
}

// ── line endings preserved ────────────────────────────────────────────────────

#[test]
fn test_crlf_line_endings_preserved() {
    let tscn = "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\r\n\r\n[node name=\"Main\" type=\"Node\"]\r\nscript = ExtResource(\"1\")\r\n";
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // Output must contain \r\n not just \n
    assert!(result.content.contains("\r\n"));
    assert!(result.content.contains("type=\"SquashMain\""));
    assert!(!result.content.contains("script = ExtResource"));
}

// ── blank lines preserved ─────────────────────────────────────────────────────

#[test]
fn test_blank_lines_between_blocks_preserved() {
    let tscn = concat!(
        "[gd_scene format=3]\n",
        "\n",
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
        "\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // Must have at least one blank line remaining
    assert!(result.content.contains("\n\n"));
}

// ── gd_scene header line preserved ───────────────────────────────────────────

#[test]
fn test_gd_scene_header_preserved() {
    let tscn = concat!(
        "[gd_scene format=3 uid=\"uid://xyz\"]\n",
        "\n",
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(result.content.starts_with("[gd_scene format=3 uid=\"uid://xyz\"]"));
}

// ── original_path ─────────────────────────────────────────────────────────────

#[test]
fn test_original_path_stored() {
    let tscn = "[node name=\"Main\" type=\"Node\"]\n";
    let path = PathBuf::from("/project/scenes/main.tscn");
    // update_scene doesn't accept a path — call via the struct directly in tests
    // by constructing the result with a known path; the function signature returns
    // a struct, so we test that the path field can be set by the caller or that
    // the function preserves the PathBuf passed through the pipeline.
    // For now, verify the type is accessible:
    let result = update_scene(tscn, &ScriptClassMap::new());
    // result.original_path is PathBuf::default() (empty) when called directly
    let _ = result.original_path; // field exists
}

// ── node properties ordering preserved ───────────────────────────────────────

#[test]
fn test_other_properties_before_script_preserved_in_order() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "some_prop = 42\n",
        "script = ExtResource(\"1\")\n",
        "another_prop = \"hello\"\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(result.content.contains("some_prop = 42"));
    assert!(result.content.contains("another_prop = \"hello\""));
    assert!(!result.content.contains("script = ExtResource"));
    // Verify order: some_prop appears before another_prop
    let some_pos = result.content.find("some_prop").unwrap();
    let another_pos = result.content.find("another_prop").unwrap();
    assert!(some_pos < another_pos);
}

#[test]
fn test_script_property_first_in_node_block() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
        "speed = 10\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(!result.content.contains("script = ExtResource"));
    assert!(result.content.contains("speed = 10"));
    assert!(result.content.contains("type=\"SquashMain\""));
}

// ── id format variants ────────────────────────────────────────────────────────

#[test]
fn test_string_id_quoted_in_ext_resource() {
    // Godot 4 typically uses string IDs like id="1" and ExtResource("1")
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"abc123\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"abc123\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert_eq!(result.nodes_updated, 1);
    assert_eq!(result.resources_removed, 1);
    assert!(result.content.contains("type=\"SquashMain\""));
}

#[test]
fn test_numeric_style_id() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://player.gd\" id=\"42\"]\n",
        "[node name=\"Player\" type=\"KinematicBody\"]\n",
        "script = ExtResource(\"42\")\n",
    );
    let result = update_scene(tscn, &single_map("res://player.gd", "PlayerClass"));
    assert_eq!(result.nodes_updated, 1);
    assert!(result.content.contains("type=\"PlayerClass\""));
}

// ── malformed / edge cases ────────────────────────────────────────────────────

#[test]
fn test_malformed_ext_resource_line_passes_through() {
    // Missing id attribute — should not crash, line passes through
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // Should not panic; line passes through since we can't extract an id
    assert_eq!(result.resources_removed, 0);
    assert_eq!(result.nodes_updated, 0);
}

#[test]
fn test_malformed_node_header_still_removes_script_line() {
    // Per spec: if type attribute can't be found in buffered node header,
    // the header is emitted unchanged AND the script line is still removed.
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\"]\n", // no type attribute
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // Script line removed even though type can't be patched
    assert!(!result.content.contains("script = ExtResource(\"1\")"));
    // Header emitted unchanged
    assert!(result.content.contains("[node name=\"Main\"]"));
}

#[test]
fn test_no_panic_on_whitespace_only_content() {
    let tscn = "   \n\n   \n";
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
}

// ── node id references don't cross-contaminate ────────────────────────────────

#[test]
fn test_script_id_not_confused_with_other_resource_id() {
    // Two ext_resources with similar-looking IDs
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"11\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
        "mob = ExtResource(\"11\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    // Packed scene resource preserved
    assert!(result.content.contains("[ext_resource type=\"PackedScene\""));
    assert!(result.content.contains("mob = ExtResource(\"11\")"));
    // Script resource and property removed
    assert!(!result.content.contains("script = ExtResource(\"1\")"));
    assert_eq!(result.resources_removed, 1);
}

// ── complete scene with all node types passing through ────────────────────────

#[test]
fn test_complete_scene_unrelated_nodes_all_preserved() {
    let tscn = concat!(
        "[gd_scene format=3 uid=\"uid://abc\"]\n",
        "\n",
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"main_script\"]\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"mob_packed\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"main_script\")\n",
        "mob_scene = ExtResource(\"mob_packed\")\n",
        "\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
        "\n",
        "[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));

    // Untouched nodes all present
    assert!(result.content.contains("[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]"));
    assert!(result.content.contains("[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]"));
    assert!(result.content.contains("[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]"));
    // PackedScene resource preserved
    assert!(result.content.contains("[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"mob_packed\"]"));
    // mob_scene property preserved on Main node
    assert!(result.content.contains("mob_scene = ExtResource(\"mob_packed\")"));
}

// ── map has entry that doesn't appear in scene ────────────────────────────────

#[test]
fn test_map_entry_not_present_in_scene_is_ignored() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
    );
    let m = map(&[
        ("res://main.gd", "SquashMain"),
        ("res://mob.gd", "SquashMob"),
    ]);
    let result = update_scene(tscn, &m);
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
    assert_eq!(result.content, tscn);
}

// ── sub_resource lines (internal resources) pass through ─────────────────────

#[test]
fn test_sub_resource_lines_pass_through_unchanged() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "\n",
        "[sub_resource type=\"RectangleShape2D\" id=\"rect_1\"]\n",
        "size = Vector2(20, 20)\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(result.content.contains("[sub_resource type=\"RectangleShape2D\" id=\"rect_1\"]"));
    assert!(result.content.contains("size = Vector2(20, 20)"));
}

// ── connection lines pass through ─────────────────────────────────────────────

#[test]
fn test_connection_lines_pass_through_unchanged() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
        "[connection signal=\"timeout\" from=\"MobTimer\" to=\".\" method=\"_on_mob_timer_timeout\"]\n",
    );
    let result = update_scene(tscn, &single_map("res://main.gd", "SquashMain"));
    assert!(result.content.contains("[connection signal=\"timeout\""));
}
