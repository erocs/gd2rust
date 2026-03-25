# API: Scene Updater (`scene_updater`)

Rewrites Godot `.tscn` scene files to replace GDScript attachments with native Rust class
names, completing the migration from GDScript to Rust/gdext.

After the transpiler generates Rust source, the Godot project's scene files still reference
the original `.gd` scripts via `script = ExtResource(...)` properties. This module removes
those references and updates the node `type` to the registered Rust class name so Godot
loads the GDExtension class instead of the old script.

This stage is the inverse of `scene_map`: the scene map *reads* `.tscn` to inform type
inference; the scene updater *writes* updated `.tscn` content.

---

## Types

```rust
use std::collections::HashMap;
use std::path::PathBuf;

/// Maps `res://` resource paths (as written in ext_resource entries) to the
/// Rust class name that replaces them.
///
/// Example: `{ "res://main.gd" → "SquashMain", "res://mob.gd" → "SquashMob" }`
pub type ScriptClassMap = HashMap<String, String>;

/// The result of updating a single scene file.
#[derive(Debug, Clone)]
pub struct UpdatedScene {
    /// The original .tscn file path (for reporting and writing back to disk).
    pub original_path: PathBuf,

    /// Complete updated file content, ready to write to disk.
    pub content: String,

    /// Number of [node] blocks whose type was changed and script property removed.
    pub nodes_updated: usize,

    /// Number of [ext_resource] script entries removed from the file.
    pub resources_removed: usize,
}
```

---

## `update_scene()`

```rust
/// Rewrite a .tscn file to replace GDScript attachments with Rust class names.
///
/// For each `[ext_resource type="Script" path="res://X.gd" id="Y"]` line where
/// `"res://X.gd"` is a key in `script_map`:
///   - The ext_resource line is removed from the output.
///   - Any `[node]` block that contains `script = ExtResource("Y")`:
///       • The node header's `type="…"` attribute is changed to the Rust class name.
///       • The `script = ExtResource("Y")` property line is removed.
///
/// Non-script ext_resource entries and nodes without matching script attachments
/// pass through unchanged.
///
/// This function is infallible. If `script_map` is empty or no matching resources
/// are found, the returned content equals the input (`nodes_updated = 0`,
/// `resources_removed = 0`). I/O is the caller's responsibility.
pub fn update_scene(content: &str, script_map: &ScriptClassMap) -> UpdatedScene;
```

---

## Transformation example

**Input** (`squash_main.tscn`):

```
[gd_scene format=3 uid="uid://abc"]

[ext_resource type="Script" path="res://main.gd" id="main_script"]
[ext_resource type="PackedScene" path="res://mob.tscn" id="mob_packed"]

[node name="Main" type="Node"]
script = ExtResource("main_script")
mob_scene = ExtResource("mob_packed")

[node name="Player" type="CharacterBody3D" parent="."]

[node name="UserInterface" type="CanvasLayer" parent="."]
[node name="Retry" type="Button" parent="UserInterface"]
```

**`script_map`:** `{ "res://main.gd" → "SquashMain" }`

**Output:**

```
[gd_scene format=3 uid="uid://abc"]

[ext_resource type="PackedScene" path="res://mob.tscn" id="mob_packed"]

[node name="Main" type="SquashMain"]
mob_scene = ExtResource("mob_packed")

[node name="Player" type="CharacterBody3D" parent="."]

[node name="UserInterface" type="CanvasLayer" parent="."]
[node name="Retry" type="Button" parent="UserInterface"]
```

**Result fields:** `nodes_updated = 1`, `resources_removed = 1`

---

## Algorithm

The transformation runs in two passes over the file's lines.

### Pass 1 — collect script resource IDs

Scan every line for the pattern:

```
[ext_resource type="Script" path="res://X.gd" id="Y"]
```

For each line where `"res://X.gd"` is a key in `script_map`:
- Record `id_map["Y"] = class_name` (the mapped Rust class)
- Add `"Y"` to `ids_to_remove`

All other `ext_resource` entries are unaffected.

### Pass 2 — rewrite

Walk lines with a small state machine:

| State | Condition | Action |
|---|---|---|
| Any | `[ext_resource ...]` and its ID is in `ids_to_remove` | Skip line; increment `resources_removed` |
| Any | `[node name=… type=… ...]` | Buffer this line; set `current_node_header` |
| In node block | `script = ExtResource("Y")` and `"Y"` in `ids_to_remove` | Patch `current_node_header` replacing `type="…"` with `type="ClassName"`; flush the (now patched) header; skip the `script` line; increment `nodes_updated` |
| In node block | Next `[…]` header or end of file | Flush buffered node header unchanged; transition state |
| Any other line | — | Emit unchanged |

> **Node header buffering:** The `[node ...]` header line must be held in a buffer because
> its `type="…"` attribute needs to be patched when a matching `script = ExtResource(...)`
> property appears later in the same block. The buffer is flushed (either patched or
> verbatim) when the next `[…]` header or EOF is encountered.

### `type` attribute patching

Within a buffered `[node ...]` line, replace the value of the `type` attribute:

```
[node name="Main" type="Node"]
                        ^^^^
                  replaced with Rust class name
→ [node name="Main" type="SquashMain"]
```

Use the same `extract_attr` / string substitution approach already used in `scene_map`.

---

## Error handling

`update_scene` is **infallible**:
- Malformed lines are emitted unchanged
- An `[ext_resource type="Script" ...]` line with no matching `script_map` entry passes through unchanged
- A `[node]` block with no `script` property passes through unchanged
- If the `type` attribute cannot be found in a buffered node header (malformed scene), the header is emitted unchanged and the `script` line is still removed

I/O errors (reading/writing files) are the caller's responsibility.

---

## Integration into Pipeline

### `PipelineConfig`

```rust
#[derive(Debug)]
pub struct PipelineConfig {
    // ... existing fields ...

    /// When true, look for .tscn files alongside each transpiled .gd file,
    /// rewrite them using update_scene(), and return results in
    /// PipelineResult::updated_scenes.
    ///
    /// The pipeline does NOT write updated scenes to disk — callers decide
    /// where to put them. See UpdatedScene::original_path for the source path.
    ///
    /// Default: false.
    pub update_scenes: bool,
}
```

### `PipelineResult`

```rust
#[derive(Debug)]
pub struct PipelineResult {
    // ... existing fields ...

    /// Updated scene file content.
    /// Populated only when PipelineConfig::update_scenes is true.
    /// Empty when update_scenes is false or no .tscn files were found.
    pub updated_scenes: Vec<UpdatedScene>,
}
```

### Pipeline `run()` — new step 7

After `emit()` succeeds (step 6), if `config.update_scenes` is true:

```
7. Scene update
   a. Build ScriptClassMap from the (gd_path, class_name) pairs collected in step 3.
      Convert each gd_path to its res:// equivalent:
        res_path = "res://" + path relative to project root (or just the filename if unknown)
   b. For each .tscn found alongside a transpiled .gd (same stem, same directory):
        content = fs::read_to_string(tscn_path)
        result = update_scene(&content, &script_map)
        collect result into updated_scenes
   c. Return updated_scenes in PipelineResult.
```

### CLI integration

`main.rs` should add:

```
--update-scenes        Rewrite .tscn files to use generated Rust class names.
                       Updated content is written to {output}/scenes/, mirroring
                       the source directory structure.
```

When `--update-scenes` is passed, after `pipeline.run()`, write each `UpdatedScene` to
`{output_dir}/scenes/{relative_path}`, creating parent directories as needed.

---

## Where to write updated scenes

The pipeline returns content but does not write files. Callers choose a strategy:

| Strategy | When to use |
|---|---|
| Write to `{output}/scenes/` | Safe default — inspect before committing |
| Overwrite `original_path` in place | After confirming the migration is complete |
| Pipe to stdout | Scripted workflows / review tools |

---

## Contract

- `update_scene` never panics
- If `script_map` is empty, `content` equals the input and both counters are 0
- Non-script `[ext_resource]` entries (type ≠ "Script") are never removed
- Node types that have no script attachment are never modified
- Line endings are preserved as-is (CRLF vs LF passes through unchanged)
- Blank lines between node blocks are preserved

---

## Example usage in tests

```rust
use gd2rust::scene_updater::{update_scene, ScriptClassMap};

#[test]
fn test_update_scene_replaces_script_with_class_type() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"1\")\n",
    );
    let mut map = ScriptClassMap::new();
    map.insert("res://main.gd".into(), "SquashMain".into());

    let result = update_scene(tscn, &map);

    assert_eq!(result.nodes_updated, 1);
    assert_eq!(result.resources_removed, 1);
    assert!(result.content.contains("type=\"SquashMain\""));
    assert!(!result.content.contains("script = ExtResource"));
    assert!(!result.content.contains("[ext_resource type=\"Script\""));
}

#[test]
fn test_update_scene_preserves_non_script_ext_resources() {
    let tscn = concat!(
        "[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"s1\"]\n",
        "[ext_resource type=\"PackedScene\" path=\"res://mob.tscn\" id=\"p1\"]\n",
        "\n",
        "[node name=\"Main\" type=\"Node\"]\n",
        "script = ExtResource(\"s1\")\n",
        "mob_scene = ExtResource(\"p1\")\n",
    );
    let mut map = ScriptClassMap::new();
    map.insert("res://main.gd".into(), "SquashMain".into());

    let result = update_scene(tscn, &map);

    assert!(result.content.contains("[ext_resource type=\"PackedScene\""));
    assert!(result.content.contains("mob_scene = ExtResource(\"p1\")"));
}

#[test]
fn test_update_scene_empty_map_is_noop() {
    let tscn = "[node name=\"Main\" type=\"Node\"]\n";
    let result = update_scene(tscn, &ScriptClassMap::new());
    assert_eq!(result.nodes_updated, 0);
    assert_eq!(result.resources_removed, 0);
    assert_eq!(result.content, tscn);
}
```
