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
    // Pass 1: collect script resource IDs that appear in script_map.
    // id_map: resource id → Rust class name
    let mut id_map: HashMap<String, String> = HashMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("[ext_resource ") {
            continue;
        }
        if extract_attr(trimmed, "type").as_deref() != Some("Script") {
            continue;
        }
        let Some(path) = extract_attr(trimmed, "path") else { continue };
        let Some(class) = script_map.get(&path) else { continue };
        let Some(id) = extract_attr(trimmed, "id") else { continue };
        id_map.insert(id, class.clone());
    }

    // Pass 2: rewrite lines.
    //
    // Node blocks are fully buffered (header + all property lines) and only
    // flushed when the next section header or EOF is encountered.  This lets
    // us patch the header's type= and drop the script= property even when
    // the script= property is not the first line in the block.
    let mut output = String::with_capacity(content.len());
    let mut nodes_updated: usize = 0;
    let mut resources_removed: usize = 0;

    // Buffer for the current node block: (header_line, [property_lines...])
    let mut node_block: Option<(String, Vec<String>)> = None;

    // Determine the line ending used so we can reproduce it faithfully.
    let line_ending = if content.contains("\r\n") { "\r\n" } else { "\n" };
    // Track whether original content ends with a newline so we can preserve it.
    let has_trailing_nl = content.ends_with('\n');

    // `str::lines()` strips trailing \r\n or \n cleanly (no empty-string artifact).
    let lines: Vec<&str> = content.lines().collect();

    let flush_node =
        |out: &mut String,
         block: (String, Vec<String>),
         id_map: &HashMap<String, String>,
         nodes_updated: &mut usize,
         le: &str| {
            let (header, props) = block;
            let script_idx = props.iter().position(|p| {
                parse_script_property(p.trim())
                    .map(|id| id_map.contains_key(&id))
                    .unwrap_or(false)
            });
            if let Some(idx) = script_idx {
                let id = parse_script_property(props[idx].trim()).unwrap();
                let class = id_map.get(&id).unwrap();
                out.push_str(&patch_type(&header, class));
                out.push_str(le);
                *nodes_updated += 1;
                for (i, prop) in props.iter().enumerate() {
                    if i != idx {
                        out.push_str(prop);
                        out.push_str(le);
                    }
                }
            } else {
                out.push_str(&header);
                out.push_str(le);
                for prop in &props {
                    out.push_str(prop);
                    out.push_str(le);
                }
            }
        };

    for line in &lines {
        let trimmed = line.trim();

        // ── ext_resource lines ────────────────────────────────────────────
        if trimmed.starts_with("[ext_resource ") {
            if let Some(block) = node_block.take() {
                flush_node(&mut output, block, &id_map, &mut nodes_updated, line_ending);
            }
            if let Some(id) = extract_attr(trimmed, "id") {
                if id_map.contains_key(&id) {
                    resources_removed += 1;
                    continue;
                }
            }
            output.push_str(line);
            output.push_str(line_ending);
            continue;
        }

        // ── node header lines ─────────────────────────────────────────────
        if trimmed.starts_with("[node ") {
            if let Some(block) = node_block.take() {
                flush_node(&mut output, block, &id_map, &mut nodes_updated, line_ending);
            }
            node_block = Some((line.to_string(), Vec::new()));
            continue;
        }

        // ── any other section header ──────────────────────────────────────
        if trimmed.starts_with('[') {
            if let Some(block) = node_block.take() {
                flush_node(&mut output, block, &id_map, &mut nodes_updated, line_ending);
            }
            output.push_str(line);
            output.push_str(line_ending);
            continue;
        }

        // ── inside a node block ───────────────────────────────────────────
        if let Some((_, props)) = node_block.as_mut() {
            props.push(line.to_string());
            continue;
        }

        // ── everything else ───────────────────────────────────────────────
        output.push_str(line);
        output.push_str(line_ending);
    }

    // Flush remaining node block at EOF.
    if let Some(block) = node_block.take() {
        flush_node(&mut output, block, &id_map, &mut nodes_updated, line_ending);
    }

    // Restore the original trailing-newline state.
    // flush_node always appends line_ending, so output may have a trailing
    // newline even when the input didn't — strip it in that case.
    if !has_trailing_nl && output.ends_with(line_ending) {
        output.truncate(output.len() - line_ending.len());
    }

    UpdatedScene {
        original_path: PathBuf::new(),
        content: output,
        nodes_updated,
        resources_removed,
    }
}

// ── helpers ───────────────────────────────────────────────────────────────────

/// Extract the value of an attribute like `name="Foo"` from a line.
fn extract_attr(line: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = line.find(needle.as_str())? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// If `line` is `script = ExtResource("id")`, return the id string.
fn parse_script_property(line: &str) -> Option<String> {
    let line = line.trim();
    let rest = line.strip_prefix("script = ExtResource(\"")?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Replace `type="old"` with `type="new_class"` in a node header line.
/// If the attribute isn't found, returns the line unchanged.
fn patch_type(line: &str, new_class: &str) -> String {
    let needle = "type=\"";
    let Some(start) = line.find(needle) else {
        return line.to_string();
    };
    let after_open = start + needle.len();
    let Some(close) = line[after_open..].find('"') else {
        return line.to_string();
    };
    let close_abs = after_open + close;
    format!("{}{}{}", &line[..after_open], new_class, &line[close_abs..])
}
