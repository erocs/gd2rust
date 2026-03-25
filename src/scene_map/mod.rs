//! Scene map — parses Godot `.tscn` text scene files and builds a
//! node-path → Godot-class-name lookup table for the TypeInferrer.
//!
//! The TypeInferrer uses this map to resolve `$Path/To/Node` expressions
//! to their exact Godot class instead of falling back to `Node`.

use std::collections::HashMap;

#[cfg(test)]
mod tests;

/// A map from scene-relative node path to Godot class name.
///
/// Paths use forward slashes and are relative to the scene root:
/// - `"Player"` — a direct child of the root node
/// - `"UserInterface/Retry"` — a child of `UserInterface`
/// - `"SpawnPath/SpawnLocation"` — deeper nesting
///
/// The root node itself is keyed by its name (e.g. `"Main"`).
#[derive(Debug, Default, Clone)]
pub struct SceneMap {
    /// node path → Godot class name
    nodes: HashMap<String, String>,
}

impl SceneMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse a `.tscn` file's content and build a `SceneMap`.
    ///
    /// Only `[node ...]` header lines are parsed; all other content is ignored.
    pub fn from_tscn(content: &str) -> Self {
        let mut map = SceneMap::new();
        for line in content.lines() {
            let line = line.trim();
            if !line.starts_with("[node ") {
                continue;
            }
            if let Some((path, class)) = parse_node_line(line) {
                map.nodes.insert(path, class);
            }
        }
        map
    }

    /// Look up the Godot class name for a node path.
    pub fn get_class(&self, path: &str) -> Option<&str> {
        self.nodes.get(path).map(|s| s.as_str())
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }
}

// ── TSCN parsing ─────────────────────────────────────────────────────────────

/// Parse a `[node name="X" type="Y" parent="Z"]` line.
/// Returns `(path, class_name)` or `None` if the line can't be parsed.
fn parse_node_line(line: &str) -> Option<(String, String)> {
    let name = extract_attr(line, "name")?;
    let class = extract_attr(line, "type")?;

    let path = match extract_attr(line, "parent") {
        None => {
            // Root node — no parent attribute
            name
        }
        Some(parent) if parent == "." => {
            // Direct child of root
            name
        }
        Some(parent) => {
            // Nested: parent path + "/" + name
            format!("{parent}/{name}")
        }
    };

    Some((path, class))
}

/// Extract the value of an attribute like `name="Foo"` from a node header line.
fn extract_attr(line: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = line.find(needle.as_str())? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}
