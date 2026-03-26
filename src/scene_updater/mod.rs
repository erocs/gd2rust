/// Scene updater — rewrites Godot `.tscn` scene files to replace GDScript
/// attachments with native Rust class names.
///
/// After the transpiler generates Rust source, the Godot project's scene files
/// still reference the original `.gd` scripts via `script = ExtResource(...)`
/// properties. This module removes those references and updates the node `type`
/// to the registered Rust class name so Godot loads the GDExtension class
/// instead of the old script.
use std::collections::HashMap;
use std::path::PathBuf;

#[cfg(test)]
mod tests;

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
pub fn update_scene(content: &str, script_map: &ScriptClassMap) -> UpdatedScene {
    unimplemented!()
}
