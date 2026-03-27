//! Class Registry — pre-pass that builds a unified lookup table of every class
//! the type inferrer and code generator may encounter.
//!
//! See `docs/api/class-registry.md` for the full API specification.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use crate::shared::{InferredType, Span, Diagnostic};

#[cfg(test)]
mod tests;

#[cfg(test)]
pub mod test_utils;

// Embedded Godot 4.6.1 extension_api.json — used when builtin_db is None.
const EMBEDDED_API: &str =
    include_str!("../../godot-extension-api/extension_api_4.6.1.json");

// ── Entry types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum ClassSource {
    Builtin,
    UserDefined { file: PathBuf },
    Extension { file: PathBuf },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamEntry {
    pub name: String,
    pub ty: InferredType,
    /// Raw `meta` field from the Godot extension_api.json (e.g. "float" for f32,
    /// "int32", "uint8", etc.).  `None` for user-defined or extension class params.
    pub meta: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodEntry {
    pub name: String,
    pub params: Vec<ParamEntry>,
    pub return_type: InferredType,
    pub is_const: bool,
    pub is_vararg: bool,
    pub is_virtual: bool,
    pub is_required: bool,
    pub is_static: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropertyEntry {
    pub name: String,
    pub ty: InferredType,
    /// Getter method name from the Godot API (e.g. "is_visible" for the `visible` property).
    pub getter_method: String,
    /// Setter method name from the Godot API (None = property is read-only).
    pub setter_method: Option<String>,
    pub is_readonly: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SignalEntry {
    pub name: String,
    pub params: Vec<ParamEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassEntry {
    pub name: String,
    pub parent: Option<String>,
    pub methods: Vec<MethodEntry>,
    pub properties: Vec<PropertyEntry>,
    pub signals: Vec<SignalEntry>,
    pub source: ClassSource,
    pub is_singleton: bool,
    /// Maps GDScript constant name (e.g. "WINDOW_MODE_FULLSCREEN") to
    /// (enum_name, variant_name), e.g. ("WindowMode", "FULLSCREEN").
    pub enum_constants: HashMap<String, (String, String)>,
}

// ── RegistryConfig ────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct RegistryConfig {
    pub builtin_db: Option<PathBuf>,
    pub extension_apis: Vec<PathBuf>,
    pub source_files: Vec<PathBuf>,
}

impl RegistryConfig {
    pub fn builtin_only() -> Self {
        RegistryConfig {
            builtin_db: None,
            extension_apis: vec![],
            source_files: vec![],
        }
    }

    pub fn with_sources(files: Vec<PathBuf>) -> Self {
        RegistryConfig {
            builtin_db: None,
            extension_apis: vec![],
            source_files: files,
        }
    }
}

// ── RegistryError ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum RegistryError {
    UnknownBase {
        class_name: String,
        base_name: String,
        span: Option<Span>,
    },
    DbLoadFailed {
        path: PathBuf,
        reason: String,
    },
    ScanFailed {
        file: PathBuf,
        reason: String,
    },
}

impl RegistryError {
    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            RegistryError::UnknownBase { class_name, base_name, span } => {
                let span = span.clone().unwrap_or_else(crate::shared::Span::dummy);
                Diagnostic::error(
                    format!("Unknown base class '{}' for '{}'", base_name, class_name),
                    span,
                )
            }
            RegistryError::DbLoadFailed { path, reason } => {
                Diagnostic::error(
                    format!("Failed to load DB '{}': {}", path.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
            RegistryError::ScanFailed { file, reason } => {
                Diagnostic::error(
                    format!("Failed to scan '{}': {}", file.display(), reason),
                    crate::shared::Span::dummy(),
                )
            }
        }
    }
}

// ── ClassRegistry ─────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct ClassRegistry {
    pub(crate) classes: HashMap<String, ClassEntry>,
    pub(crate) version: String,
}

impl ClassRegistry {
    pub fn build(config: RegistryConfig) -> Result<ClassRegistry, Vec<RegistryError>> {
        let mut errors: Vec<RegistryError> = vec![];

        // ── Load builtin JSON ─────────────────────────────────────────────────
        let json_str = if let Some(ref path) = config.builtin_db {
            match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => return Err(vec![RegistryError::DbLoadFailed {
                    path: path.clone(),
                    reason: e.to_string(),
                }]),
            }
        } else {
            EMBEDDED_API.to_string()
        };

        let db_path = config.builtin_db
            .clone()
            .unwrap_or_else(|| PathBuf::from("<embedded>"));

        let (mut classes, version) = match parse_api_json(&json_str) {
            Ok(r) => r,
            Err(e) => return Err(vec![RegistryError::DbLoadFailed {
                path: db_path,
                reason: e,
            }]),
        };

        // ── Load supplemental extension_apis ─────────────────────────────────
        for ext_path in &config.extension_apis {
            let ext_str = match std::fs::read_to_string(ext_path) {
                Ok(s) => s,
                Err(e) => return Err(vec![RegistryError::DbLoadFailed {
                    path: ext_path.clone(),
                    reason: e.to_string(),
                }]),
            };
            let (ext_classes, _) = match parse_api_json(&ext_str) {
                Ok(r) => r,
                Err(e) => return Err(vec![RegistryError::DbLoadFailed {
                    path: ext_path.clone(),
                    reason: e,
                }]),
            };
            for (name, entry) in ext_classes {
                classes.entry(name).or_insert(entry);
            }
        }

        // ── Scan source files (two-pass) ─────────────────────────────────────
        // First pass: register class names and extends so the base-validation
        // step can see all user classes.  Second pass (below) fills in methods
        // and properties via a full AST parse.
        let mut source_contents: Vec<(PathBuf, String)> = vec![];
        for file in &config.source_files {
            match std::fs::read_to_string(file) {
                Err(e) => errors.push(RegistryError::ScanFailed {
                    file: file.clone(),
                    reason: e.to_string(),
                }),
                Ok(content) => {
                    if let Some(entry) = scan_gd_file(file, &content) {
                        classes.insert(entry.name.clone(), entry);
                    }
                    source_contents.push((file.clone(), content));
                }
            }
        }

        // ── Validate bases ────────────────────────────────────────────────────
        // Collect in a snapshot to avoid borrow conflict
        let entries: Vec<(String, Option<String>)> = classes
            .values()
            .map(|e| (e.name.clone(), e.parent.clone()))
            .collect();

        for (name, parent) in entries {
            if let Some(base) = parent {
                if !classes.contains_key(&base) {
                    errors.push(RegistryError::UnknownBase {
                        class_name: name,
                        base_name: base,
                        span: None,
                    });
                }
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        // ── Second pass: populate methods and properties via full AST parse ───
        for (file, content) in &source_contents {
            if let Some(full_entry) = scan_gd_file_full(file, content) {
                if let Some(entry) = classes.get_mut(&full_entry.name) {
                    entry.methods = full_entry.methods;
                    entry.properties = full_entry.properties;
                }
            }
        }

        Ok(ClassRegistry { classes, version })
    }

    /// Internal constructor used by test helpers to build a filtered registry.
    #[cfg(test)]
    pub(crate) fn from_map(classes: HashMap<String, ClassEntry>, version: String) -> Self {
        ClassRegistry { classes, version }
    }

    pub fn class_count(&self) -> usize { self.classes.len() }

    pub fn get(&self, name: &str) -> Option<&ClassEntry> {
        self.classes.get(name)
    }

    pub fn is_known(&self, name: &str) -> bool {
        !name.is_empty() && self.classes.contains_key(name)
    }

    pub fn inheritance_chain(&self, name: &str) -> Vec<&ClassEntry> {
        let mut result = Vec::new();
        let mut current = name.to_string();
        let mut seen = HashSet::new();
        loop {
            if seen.contains(&current) { break; } // cycle guard
            seen.insert(current.clone());
            match self.classes.get(&current) {
                Some(entry) => {
                    let parent = entry.parent.clone();
                    result.push(entry);
                    match parent {
                        Some(p) => current = p,
                        None => break,
                    }
                }
                None => break,
            }
        }
        result
    }

    pub fn is_subclass_of(&self, candidate: &str, target: &str) -> bool {
        self.inheritance_chain(candidate)
            .iter()
            .any(|e| e.name == target)
    }

    pub fn resolve_method(&self, class: &str, method: &str) -> Option<&MethodEntry> {
        self.inheritance_chain(class)
            .into_iter()
            .find_map(|e| e.methods.iter().find(|m| m.name == method))
    }

    pub fn is_virtual_method(&self, class: &str, method: &str) -> bool {
        self.resolve_method(class, method)
            .map_or(false, |m| m.is_virtual)
    }

    pub fn virtual_trait_name(&self, class: &str) -> Option<String> {
        if self.is_known(class) {
            Some(format!("I{class}"))
        } else {
            None
        }
    }

    pub fn resolve_property(&self, class: &str, prop: &str) -> Option<&PropertyEntry> {
        self.inheritance_chain(class)
            .into_iter()
            .find_map(|e| e.properties.iter().find(|p| p.name == prop))
    }

    /// Returns the getter call string (e.g. `"get_velocity()"`) for a property of
    /// `class` (or any ancestor), or `None` if the property is unknown.
    pub fn resolve_property_getter(&self, class: &str, prop: &str) -> Option<String> {
        let entry = self.resolve_property(class, prop)?;
        if entry.getter_method.is_empty() {
            None
        } else {
            Some(format!("{}()", entry.getter_method))
        }
    }

    /// Returns the setter method name (e.g. `"set_velocity"`) for a property of
    /// `class` (or any ancestor), or `None` if the property is unknown or read-only.
    pub fn resolve_property_setter(&self, class: &str, prop: &str) -> Option<String> {
        let entry = self.resolve_property(class, prop)?;
        entry.setter_method.clone().filter(|s| !s.is_empty())
    }

    pub fn resolve_signal(&self, class: &str, signal: &str) -> Option<&SignalEntry> {
        self.inheritance_chain(class)
            .into_iter()
            .find_map(|e| e.signals.iter().find(|s| s.name == signal))
    }

    /// Look up a GDScript class enum constant (e.g. `("DisplayServer", "WINDOW_MODE_FULLSCREEN")`)
    /// and return `(enum_name, variant_short_name)`, e.g. `("WindowMode", "FULLSCREEN")`.
    pub fn resolve_enum_constant(&self, class: &str, constant: &str) -> Option<(String, String)> {
        self.inheritance_chain(class)
            .into_iter()
            .find_map(|e| e.enum_constants.get(constant).cloned())
    }

    pub fn class_names(&self) -> impl Iterator<Item = &str> + '_ {
        self.classes.keys().map(|s| s.as_str())
    }

    pub fn user_classes(&self) -> impl Iterator<Item = &ClassEntry> + '_ {
        self.classes
            .values()
            .filter(|e| matches!(e.source, ClassSource::UserDefined { .. }))
    }

    pub fn godot_version(&self) -> &str {
        &self.version
    }
}

// ── JSON parsing helpers ──────────────────────────────────────────────────────

/// Returns `true` if any argument of this method has a C-pointer type (`*`).
fn has_cptr_arg(method: &serde_json::Value) -> bool {
    method["arguments"]
        .as_array()
        .map(|args| {
            args.iter()
                .any(|a| a["type"].as_str().unwrap_or("").contains('*'))
        })
        .unwrap_or(false)
}

/// Map a Godot type string from extension_api.json to `InferredType`.
fn parse_godot_type(type_str: &str) -> InferredType {
    if let Some(rest) = type_str.strip_prefix("enum::") {
        return match rest.split_once('.') {
            Some((class, name)) =>
                InferredType::Enum { class: Some(class.into()), name: name.into() },
            None =>
                InferredType::Enum { class: None, name: rest.into() },
        };
    }
    if let Some(rest) = type_str.strip_prefix("bitfield::") {
        return match rest.split_once('.') {
            Some((class, name)) =>
                InferredType::Bitfield { class: Some(class.into()), name: name.into() },
            None =>
                InferredType::Bitfield { class: None, name: rest.into() },
        };
    }
    if let Some(elem) = type_str.strip_prefix("typedarray::") {
        return InferredType::TypedArray(Box::new(parse_godot_type(elem)));
    }
    match type_str {
        "void" | ""           => InferredType::Void,
        "bool"                => InferredType::Bool,
        "int"                 => InferredType::Int,
        "float"               => InferredType::Float,
        "String"              => InferredType::GdString,
        "StringName"          => InferredType::StringName,
        "NodePath"            => InferredType::NodePath,
        "Vector2"             => InferredType::Vector2,
        "Vector2i"            => InferredType::Vector2i,
        "Vector3"             => InferredType::Vector3,
        "Vector3i"            => InferredType::Vector3i,
        "Vector4"             => InferredType::Vector4,
        "Color"               => InferredType::Color,
        "Rect2"               => InferredType::Rect2,
        "Rect2i"              => InferredType::Rect2i,
        "Transform2D"         => InferredType::Transform2D,
        "Transform3D"         => InferredType::Transform3D,
        "Basis"               => InferredType::Basis,
        "Quaternion"          => InferredType::Quaternion,
        "Plane"               => InferredType::Plane,
        "AABB"                => InferredType::Aabb,
        "Projection"          => InferredType::Projection,
        "RID"                 => InferredType::Rid,
        "Callable"            => InferredType::Callable,
        "Signal"              => InferredType::Signal,
        "Variant"             => InferredType::Variant,
        "Array"               => InferredType::UntypedArray,
        "Dictionary"          => InferredType::Dictionary,
        "PackedByteArray"     => InferredType::PackedByteArray,
        "PackedInt32Array"    => InferredType::PackedInt32Array,
        "PackedInt64Array"    => InferredType::PackedInt64Array,
        "PackedFloat32Array"  => InferredType::PackedFloat32Array,
        "PackedFloat64Array"  => InferredType::PackedFloat64Array,
        "PackedStringArray"   => InferredType::PackedStringArray,
        "PackedVector2Array"  => InferredType::PackedVector2Array,
        "PackedVector3Array"  => InferredType::PackedVector3Array,
        "PackedColorArray"    => InferredType::PackedColorArray,
        other                 => InferredType::Class(other.to_string()),
    }
}

/// Convert CamelCase → SCREAMING_SNAKE (e.g. "WindowMode" → "WINDOW_MODE").
fn camel_to_screaming_snake(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for (i, c) in s.char_indices() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        for u in c.to_uppercase() {
            out.push(u);
        }
    }
    out
}

fn parse_params(args: &serde_json::Value) -> Vec<ParamEntry> {
    args.as_array()
        .map(|arr| {
            arr.iter()
                .map(|a| ParamEntry {
                    name: a["name"].as_str().unwrap_or("").to_string(),
                    ty: parse_godot_type(a["type"].as_str().unwrap_or("")),
                    meta: a["meta"].as_str().map(|s| s.to_string()),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Parse the builtin extension_api.json into a class map and version string.
fn parse_api_json(
    json_str: &str,
) -> Result<(HashMap<String, ClassEntry>, String), String> {
    let data: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| e.to_string())?;

    let version = format!(
        "{}.{}.{}",
        data["header"]["version_major"].as_u64().unwrap_or(4),
        data["header"]["version_minor"].as_u64().unwrap_or(0),
        data["header"]["version_patch"].as_u64().unwrap_or(0),
    );

    // Build singleton set
    let singletons: HashSet<String> = data["singletons"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|s| s["name"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let mut classes: HashMap<String, ClassEntry> = HashMap::new();

    let empty_arr = serde_json::Value::Array(vec![]);

    for cls in data["classes"].as_array().unwrap_or(&vec![]) {
        let name = match cls["name"].as_str() {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => continue,
        };

        let parent = cls["inherits"].as_str().map(String::from);
        let is_singleton = singletons.contains(&name);

        // Methods — filter out C-pointer ones
        let methods: Vec<MethodEntry> = cls["methods"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .filter(|m| !has_cptr_arg(m))
            .map(|m| {
                let return_type = m["return_value"]["type"]
                    .as_str()
                    .map(parse_godot_type)
                    .unwrap_or(InferredType::Void);
                MethodEntry {
                    name: m["name"].as_str().unwrap_or("").to_string(),
                    params: parse_params(&m["arguments"]),
                    return_type,
                    is_const: m["is_const"].as_bool().unwrap_or(false),
                    is_vararg: m["is_vararg"].as_bool().unwrap_or(false),
                    is_virtual: m["is_virtual"].as_bool().unwrap_or(false),
                    is_required: m["is_required"].as_bool().unwrap_or(false),
                    is_static: m["is_static"].as_bool().unwrap_or(false),
                }
            })
            .collect();

        // Properties
        let properties: Vec<PropertyEntry> = cls["properties"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|p| {
                let setter_method = p.get("setter")
                    .and_then(|s| s.as_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string());
                PropertyEntry {
                    name: p["name"].as_str().unwrap_or("").to_string(),
                    ty: parse_godot_type(p["type"].as_str().unwrap_or("")),
                    getter_method: p.get("getter")
                        .and_then(|g| g.as_str())
                        .unwrap_or("")
                        .to_string(),
                    is_readonly: setter_method.is_none(),
                    setter_method,
                }
            })
            .collect();

        // Signals
        let signals: Vec<SignalEntry> = cls["signals"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|s| SignalEntry {
                name: s["name"].as_str().unwrap_or("").to_string(),
                params: parse_params(s.get("arguments").unwrap_or(&empty_arr)),
            })
            .collect();

        // Enum constants: map GDScript name → (EnumName, VariantShortName)
        let mut enum_constants: HashMap<String, (String, String)> = HashMap::new();
        if let Some(enums) = cls["enums"].as_array() {
            for enum_entry in enums {
                let enum_name = match enum_entry["name"].as_str() {
                    Some(n) if !n.is_empty() => n.to_string(),
                    _ => continue,
                };
                // Compute SCREAMING_SNAKE prefix from CamelCase enum name
                let prefix = camel_to_screaming_snake(&enum_name) + "_";
                if let Some(values) = enum_entry["values"].as_array() {
                    for val in values {
                        let const_name = match val["name"].as_str() {
                            Some(n) if !n.is_empty() => n.to_string(),
                            _ => continue,
                        };
                        let variant = const_name.strip_prefix(&prefix)
                            .unwrap_or(&const_name)
                            .to_string();
                        enum_constants.insert(const_name, (enum_name.clone(), variant));
                    }
                }
            }
        }

        classes.insert(name.clone(), ClassEntry {
            name,
            parent,
            methods,
            properties,
            signals,
            source: ClassSource::Builtin,
            is_singleton,
            enum_constants,
        });
    }

    Ok((classes, version))
}

/// Full GDScript scanner: lex + parse the file and extract methods and properties
/// in addition to the class_name/extends header.
fn scan_gd_file_full(file: &PathBuf, content: &str) -> Option<ClassEntry> {
    let (tokens, _) = crate::lexer::lex(content, file.clone());
    let (ast_file, _) = crate::parser::parse(&tokens);

    let class_name = ast_file.class_name.as_ref()?.value.clone();
    let extends = ast_file.extends.as_ref().map(|s| s.value.clone());

    let methods: Vec<MethodEntry> = ast_file.items.iter()
        .filter_map(|item| {
            if let crate::ast::Item::Func(func) = item {
                let params: Vec<ParamEntry> = func.params.iter()
                    .map(|p| ParamEntry {
                        name: p.name.value.clone(),
                        ty: p.type_hint.as_ref()
                            .map(|th| resolve_type_name(th.name()))
                            .unwrap_or(InferredType::Variant),
                        meta: None,
                    })
                    .collect();
                let return_type = func.return_type.as_ref()
                    .map(|rt| resolve_type_name(rt.name()))
                    .unwrap_or(InferredType::Void);
                Some(MethodEntry {
                    name: func.name.value.clone(),
                    params,
                    return_type,
                    is_const: false,
                    is_vararg: false,
                    is_virtual: false,
                    is_required: false,
                    is_static: func.is_static,
                })
            } else {
                None
            }
        })
        .collect();

    let properties: Vec<PropertyEntry> = ast_file.items.iter()
        .filter_map(|item| {
            if let crate::ast::Item::ClassVar(var) = item {
                let ty = var.type_hint.as_ref()
                    .map(|th| resolve_type_name(th.name()))
                    .unwrap_or(InferredType::Variant);
                Some(PropertyEntry {
                    name: var.name.value.clone(),
                    ty,
                    getter_method: String::new(),
                    setter_method: None,
                    is_readonly: false,
                })
            } else {
                None
            }
        })
        .collect();

    Some(ClassEntry {
        name: class_name,
        parent: extends,
        methods,
        properties,
        signals: vec![],
        source: ClassSource::UserDefined { file: file.clone() },
        is_singleton: false,
        enum_constants: HashMap::new(),
    })
}

/// Resolve a GDScript type name string to `InferredType` using only built-in
/// knowledge (no ClassRegistry available at scan time).  Unknown names become
/// `Class(name)` so that user-class references remain typed.
fn resolve_type_name(name: &str) -> InferredType {
    match name {
        "int"           => InferredType::Int,
        "float"         => InferredType::Float,
        "bool"          => InferredType::Bool,
        "String"        => InferredType::GdString,
        "StringName"    => InferredType::StringName,
        "NodePath"      => InferredType::NodePath,
        "Vector2"       => InferredType::Vector2,
        "Vector2i"      => InferredType::Vector2i,
        "Vector3"       => InferredType::Vector3,
        "Vector3i"      => InferredType::Vector3i,
        "Vector4"       => InferredType::Vector4,
        "Color"         => InferredType::Color,
        "Rect2"         => InferredType::Rect2,
        "Rect2i"        => InferredType::Rect2i,
        "Transform2D"   => InferredType::Transform2D,
        "Transform3D"   => InferredType::Transform3D,
        "Basis"         => InferredType::Basis,
        "Quaternion"    => InferredType::Quaternion,
        "Plane"         => InferredType::Plane,
        "AABB"          => InferredType::Aabb,
        "Projection"    => InferredType::Projection,
        "Array"         => InferredType::UntypedArray,
        "Dictionary"    => InferredType::Dictionary,
        "Callable"      => InferredType::Callable,
        "Signal"        => InferredType::Signal,
        "RID"           => InferredType::Rid,
        "Variant"       => InferredType::Variant,
        "void"          => InferredType::Void,
        other           => InferredType::Class(other.to_string()),
    }
}

/// Minimal GDScript scanner: extract `class_name` and `extends` from a .gd file.
fn scan_gd_file(file: &PathBuf, content: &str) -> Option<ClassEntry> {
    let mut class_name: Option<String> = None;
    let mut extends: Option<String> = None;

    for line in content.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("class_name") {
            let name = rest.split_whitespace().next()?.to_string();
            class_name = Some(name);
        } else if let Some(rest) = line.strip_prefix("extends") {
            let base = rest.split_whitespace().next()?.to_string();
            extends = Some(base);
        }
    }

    let name = class_name?;
    Some(ClassEntry {
        name: name.clone(),
        parent: extends,
        methods: vec![],
        properties: vec![],
        signals: vec![],
        source: ClassSource::UserDefined { file: file.clone() },
        is_singleton: false,
        enum_constants: HashMap::new(),
    })
}
