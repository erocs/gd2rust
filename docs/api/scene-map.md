# API: Scene Map (`scene_map`)

Parses Godot `.tscn` text scene files and builds a node-path → Godot-class-name lookup
table for the Type Inferrer.

The scene map is the bridge between a Godot project's scene tree and the transpiler's
type inference. Without it, `$UserInterface/Retry` produces `Class("Node")`. With it,
the inferrer knows the node at that path is a `Button` and generates
`get_node_as::<Button>(...)` instead.

---

## `SceneMap`

```rust
/// A map from scene-relative node path to Godot class name.
///
/// Paths use forward slashes and are relative to the scene root:
///   "Player"                  — direct child of the root node
///   "UserInterface/Retry"     — child of UserInterface
///   "SpawnPath/SpawnLocation" — two levels deep
///   "Main"                    — the root node itself
#[derive(Debug, Default, Clone)]
pub struct SceneMap { /* private */ }

impl SceneMap {
    /// Create an empty map.
    pub fn new() -> Self;

    /// Parse the text content of a `.tscn` file and build a SceneMap.
    ///
    /// Only `[node ...]` header lines are read; all other content is ignored.
    /// This function is infallible — malformed or unrecognised lines are skipped.
    pub fn from_tscn(content: &str) -> Self;

    /// Look up the Godot class name for a node path.
    /// Returns None if the path is not present in this map.
    pub fn get_class(&self, path: &str) -> Option<&str>;

    pub fn is_empty(&self) -> bool;
    pub fn len(&self) -> usize;
}
```

---

## Path derivation rules

Node paths are constructed from the `[node name="X" type="Y" parent="Z"]` header line:

| `parent` attribute | Resulting path |
|---|---|
| Absent (root node) | `name` |
| `"."` (child of root) | `name` |
| `"Foo"` | `Foo/name` |
| `"Foo/Bar"` | `Foo/Bar/name` |

Paths are **case-sensitive** and **exact**. The root node is keyed by its name (not by
an empty string).

---

## `.tscn` format (relevant subset)

```
[gd_scene format=3 uid="uid://..."]

[ext_resource type="Script" path="res://main.gd" id="main_script"]
[ext_resource type="PackedScene" path="res://mob.tscn" id="mob_packed"]

[node name="Main" type="Node"]
script = ExtResource("main_script")
mob_scene = ExtResource("mob_packed")

[node name="SpawnPath" type="Path3D" parent="."]
[node name="SpawnLocation" type="PathFollow3D" parent="SpawnPath"]
[node name="UserInterface" type="CanvasLayer" parent="."]
[node name="Retry" type="Button" parent="UserInterface"]
[node name="Player" type="CharacterBody3D" parent="."]
```

`from_tscn` parses only the `[node ...]` lines above. The `ext_resource` and property
lines (`script = ...`, `mob_scene = ...`) are ignored by the scene map — they are handled
by the scene updater stage.

---

## Integration with the Type Inferrer

The pipeline loads a `SceneMap` for each `.gd` file being transpiled by looking for a
`.tscn` file with the same stem in the same directory (e.g. `main.gd` → `main.tscn`).
If no `.tscn` exists the inferrer receives `None` and falls back to the last-segment
heuristic.

```rust
// In Pipeline::run(), per file:
let scene_map = load_scene_map_for(&gd_path, verbose);
let infer_result = infer_with_scene_map(ast_file, &registry, scene_map.as_ref());
```

Node path resolution priority (see `type-inferrer.md`):
1. `SceneMap::get_class(path)` — exact scene data
2. `registry.is_known(last_segment)` — last-segment heuristic
3. `Class("Node")` — fallback

---

## Example

```rust
use gd2rust::scene_map::SceneMap;

let tscn = r#"
[node name="Main" type="Node"]
[node name="Player" type="CharacterBody3D" parent="."]
[node name="SpawnPath" type="Path3D" parent="."]
[node name="SpawnLocation" type="PathFollow3D" parent="SpawnPath"]
[node name="UserInterface" type="CanvasLayer" parent="."]
[node name="Retry" type="Button" parent="UserInterface"]
"#;

let map = SceneMap::from_tscn(tscn);

assert_eq!(map.get_class("Player"),                    Some("CharacterBody3D"));
assert_eq!(map.get_class("SpawnPath/SpawnLocation"),   Some("PathFollow3D"));
assert_eq!(map.get_class("UserInterface/Retry"),       Some("Button"));
assert_eq!(map.get_class("Main"),                      Some("Node"));
assert_eq!(map.get_class("NonExistent"),               None);
```

---

## Contract

- `from_tscn` never panics; malformed lines produce no entry and no diagnostic
- Paths are case-sensitive
- The root node (no `parent` attribute) is keyed by its own `name`
- `parent="."` and absent `parent` produce the same path form (`name` only)
- Lines that are not `[node ...]` headers are silently ignored
- Two nodes at the same computed path (malformed scene) — last one wins (undefined by Godot)
