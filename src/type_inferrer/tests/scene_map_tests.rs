use super::*;
use crate::scene_map::SceneMap;

fn infer_with_map(source: &str, tscn: &str) -> InferResult {
    let registry = crate::class_registry::ClassRegistry::build(
        crate::class_registry::RegistryConfig::builtin_only(),
    )
    .unwrap();
    let (tokens, _) = crate::lexer::lex(source, PathBuf::from("test.gd"));
    let (file, _) = crate::parser::parse(&tokens);
    let scene_map = SceneMap::from_tscn(tscn);
    infer_with_scene_map(file, &registry, Some(&scene_map))
}

// ── GetNode / $shorthand ──────────────────────────────────────────────────────

#[test]
fn test_getnode_scene_map_overrides_segment_heuristic() {
    // "Player" is in the scene as CharacterBody3D, not a Godot built-in name
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"Player\" type=\"CharacterBody3D\" parent=\".\"]\n",
    );
    let result = infer_with_map("var x = $Player\n", tscn);
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("CharacterBody3D".to_string())));
}

#[test]
fn test_getnode_scene_map_resolves_path() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"UserInterface\" type=\"CanvasLayer\" parent=\".\"]\n",
        "[node name=\"Retry\" type=\"Button\" parent=\"UserInterface\"]\n",
    );
    let result = infer_with_map("var x = $UserInterface/Retry\n", tscn);
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Button".to_string())));
}

#[test]
fn test_getnode_scene_map_spawn_location() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"SpawnPath\" type=\"Path3D\" parent=\".\"]\n",
        "[node name=\"SpawnLocation\" type=\"PathFollow3D\" parent=\"SpawnPath\"]\n",
    );
    // get_node(^"SpawnPath/SpawnLocation") is represented in AST as GetNode
    let result = infer_with_map("var x = $SpawnPath/SpawnLocation\n", tscn);
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("PathFollow3D".to_string())));
}

#[test]
fn test_getnode_falls_back_to_segment_when_not_in_scene_map() {
    // DirectionalLight3D is a known Godot class → infer from last segment
    let tscn = "[node name=\"Main\" type=\"Node\"]\n";
    let result = infer_with_map("var x = $DirectionalLight3D\n", tscn);
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("DirectionalLight3D".to_string())));
}

#[test]
fn test_getnode_falls_back_to_node_when_unknown() {
    // "Foo" is not in scene map and not a Godot class
    let tscn = "[node name=\"Main\" type=\"Node\"]\n";
    let result = infer_with_map("var x = $Foo\n", tscn);
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
}

#[test]
fn test_getnode_no_scene_map_falls_back_to_segment_heuristic() {
    // Without a scene map, $DirectionalLight3D → DirectionalLight3D (known class)
    let result = infer_str("var x = $DirectionalLight3D\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("DirectionalLight3D".to_string())));
}

#[test]
fn test_getnode_no_scene_map_unknown_name_gives_node() {
    let result = infer_str("var x = $Player\n");
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("Node".to_string())));
}

// ── Explicit get_node(^"path") calls ─────────────────────────────────────────

#[test]
fn test_explicit_get_node_call_uses_scene_map() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"SpawnPath\" type=\"Path3D\" parent=\".\"]\n",
        "[node name=\"SpawnLocation\" type=\"PathFollow3D\" parent=\"SpawnPath\"]\n",
    );
    // get_node(^"SpawnPath/SpawnLocation") — explicit call with NodePath literal
    let result = infer_with_map(
        "extends Node\nfunc f():\n\tvar x = get_node(^\"SpawnPath/SpawnLocation\")\n",
        tscn,
    );
    let func = result.file.items[0].as_func().unwrap();
    let stmt = &func.body[0];
    if let crate::ast::StmtKind::VarDecl(v) = &stmt.kind {
        let init = v.initializer.as_ref().unwrap();
        assert_eq!(init.inferred_type, Some(InferredType::Class("PathFollow3D".to_string())));
    } else {
        panic!("expected var decl");
    }
}

// ── UniqueNode / %shorthand ───────────────────────────────────────────────────

#[test]
fn test_unique_node_scene_map_resolves_class() {
    let tscn = concat!(
        "[node name=\"Main\" type=\"Node\"]\n",
        "[node name=\"health_bar\" type=\"ProgressBar\" parent=\".\"]\n",
    );
    let result = infer_with_map("var x = %health_bar\n", tscn);
    let v = result.file.items[0].as_class_var().unwrap();
    assert_eq!(v.inferred_type, Some(InferredType::Class("ProgressBar".to_string())));
}
