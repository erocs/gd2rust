//! Code Generator — traverses a fully-annotated `ast::File` and emits target-language
//! source text.
//!
//! See `docs/api/codegen.md` for the full API specification.

use std::collections::{HashSet, HashMap};
use crate::ast::{
    File, Item, ClassVar, Func, Signal, Annotation, InnerClass,
    Stmt, StmtKind, Expr, ExprKind, BinOp, UnaryOp, AugAssignOp,
    MatchPattern,
};
use crate::shared::{Span, Diagnostic, TypeEnv, InferredType};
use crate::type_map::TypeMap;
use crate::api_map::ApiMap;

#[cfg(test)]
mod tests;

// ── GeneratedSource ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedSource {
    pub class_name: String,
    pub source: String,
    pub imports: Vec<String>,
    pub crate_deps: Vec<String>,
    /// External (registry) crate dependencies emitted as version deps in Cargo.toml,
    /// e.g. `("gdext_coroutines", "0.1")` → `gdext_coroutines = "0.1"`.
    pub external_crate_deps: Vec<(String, String)>,
}

impl GeneratedSource {
    pub fn into_full_source(self) -> String {
        if self.imports.is_empty() {
            self.source
        } else {
            let mut out = self.imports.join("\n");
            out.push('\n');
            out.push_str(&self.source);
            out
        }
    }
}

// ── CodegenError ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum CodegenError {
    UnannotatedNode {
        description: String,
        span: Span,
    },
    InvalidOutput {
        description: String,
        span: Span,
    },
    UnsupportedConstruct {
        description: String,
        span: Span,
    },
}

impl CodegenError {
    pub fn is_fatal(&self) -> bool {
        matches!(self, CodegenError::UnannotatedNode { .. } | CodegenError::InvalidOutput { .. })
    }

    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            CodegenError::UnannotatedNode { description, span } => {
                Diagnostic::error(description.clone(), span.clone())
            }
            CodegenError::InvalidOutput { description, span } => {
                Diagnostic::error(description.clone(), span.clone())
            }
            CodegenError::UnsupportedConstruct { description, span } => {
                Diagnostic::warning(description.clone(), span.clone())
            }
        }
    }
}

// ── generate() ────────────────────────────────────────────────────────────────

pub fn generate(
    file: &File,
    _type_env: &TypeEnv,
    type_map: &dyn TypeMap,
    api_map: &dyn ApiMap,
    transpile_names: &HashSet<String>,
    user_class_parents: &HashMap<String, String>,
) -> (GeneratedSource, Vec<CodegenError>) {
    let mut gen = Generator::new(type_map, api_map, transpile_names, user_class_parents, file);
    let src = gen.run(file);
    (src, gen.errors)
}

// ── Naming helpers ────────────────────────────────────────────────────────────

/// CamelCase → snake_case (e.g. "DirectionalLight3D" → "directional_light_3d").
fn to_snake_case(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let next = chars.get(i + 1).copied();
        if c.is_uppercase() {
            let boundary = match prev {
                Some(p) if p.is_lowercase() => true,
                Some(p) if p.is_uppercase() => next.map_or(false, |n| n.is_lowercase()),
                _ => false,
            };
            if boundary { out.push('_'); }
            out.extend(c.to_lowercase());
        } else if c.is_ascii_digit() {
            if prev.map_or(false, |p| p.is_alphabetic()) {
                out.push('_');
            }
            out.push(c);
        } else {
            out.push(c);
        }
    }
    out
}

/// Strip the SCREAMING_SNAKE prefix derived from `enum_name` from a GDScript
/// constant name.  E.g. enum_name="WindowMode", const="WINDOW_MODE_FULLSCREEN"
/// → "FULLSCREEN".
fn strip_enum_prefix<'a>(enum_name: &str, const_name: &'a str) -> &'a str {
    // Godot uses abbreviated prefixes for some enum types that don't match the
    // standard CamelCase→SCREAMING_SNAKE conversion. Check overrides first.
    let override_prefix: Option<&str> = match enum_name {
        "TransitionType" => Some("TRANS_"),
        "EaseType"       => Some("EASE_"),
        _ => None,
    };
    if let Some(prefix) = override_prefix {
        if let Some(stripped) = const_name.strip_prefix(prefix) {
            return stripped;
        }
    }
    // Build the standard prefix: CamelCase → SCREAMING_SNAKE + "_"
    let mut prefix = String::with_capacity(enum_name.len() + 5);
    for (i, c) in enum_name.char_indices() {
        if c.is_uppercase() && i > 0 {
            prefix.push('_');
        }
        for u in c.to_uppercase() {
            prefix.push(u);
        }
    }
    prefix.push('_');
    const_name.strip_prefix(prefix.as_str()).unwrap_or(const_name)
}

// ── Variant-param inference helpers ───────────────────────────────────────────

/// Walk all statements and collect field accesses on the named variables.
/// Returns: param_name → set of fields accessed (e.g. "x", "y", "z").
fn collect_field_accesses(stmts: &[Stmt], names: &HashSet<String>) -> HashMap<String, HashSet<String>> {
    let mut acc: HashMap<String, HashSet<String>> = HashMap::new();
    for s in stmts { walk_stmt(s, names, &mut acc); }
    acc
}

fn walk_stmt(stmt: &Stmt, names: &HashSet<String>, acc: &mut HashMap<String, HashSet<String>>) {
    match &stmt.kind {
        StmtKind::ExprStmt(e) => walk_expr(e, names, acc),
        StmtKind::Assign(a) => { walk_expr(&a.target, names, acc); walk_expr(&a.value, names, acc); }
        StmtKind::AugAssign(a) => { walk_expr(&a.target, names, acc); walk_expr(&a.value, names, acc); }
        StmtKind::VarDecl(v) => { if let Some(e) = &v.initializer { walk_expr(e, names, acc); } }
        StmtKind::Return(Some(e)) => walk_expr(e, names, acc),
        StmtKind::If(i) => {
            walk_expr(&i.condition, names, acc);
            for s in &i.then_body { walk_stmt(s, names, acc); }
            for elif in &i.elif_branches {
                walk_expr(&elif.condition, names, acc);
                for s in &elif.body { walk_stmt(s, names, acc); }
            }
            if let Some(b) = &i.else_body { for s in b { walk_stmt(s, names, acc); } }
        }
        StmtKind::For(f) => {
            walk_expr(&f.iterable, names, acc);
            for s in &f.body { walk_stmt(s, names, acc); }
        }
        StmtKind::While(w) => {
            walk_expr(&w.condition, names, acc);
            for s in &w.body { walk_stmt(s, names, acc); }
        }
        StmtKind::Match(m) => {
            walk_expr(&m.value, names, acc);
            for arm in &m.arms {
                if let Some(g) = &arm.guard { walk_expr(g, names, acc); }
                for s in &arm.body { walk_stmt(s, names, acc); }
            }
        }
        StmtKind::Assert { condition, message } => {
            walk_expr(condition, names, acc);
            if let Some(m) = message { walk_expr(m, names, acc); }
        }
        StmtKind::ChainedAssign { targets, value } => {
            for t in targets { walk_expr(t, names, acc); }
            walk_expr(value, names, acc);
        }
        _ => {}
    }
}

fn walk_expr(expr: &Expr, names: &HashSet<String>, acc: &mut HashMap<String, HashSet<String>>) {
    match &expr.kind {
        ExprKind::Attribute(base, field) => {
            if let ExprKind::Name(n) = &base.kind {
                if names.contains(n.as_str()) {
                    acc.entry(n.clone()).or_default().insert(field.value.clone());
                }
            }
            walk_expr(base, names, acc);
        }
        ExprKind::Call { callee, args, kwargs } => {
            walk_expr(callee, names, acc);
            for a in args { walk_expr(a, names, acc); }
            for (_, v) in kwargs { walk_expr(v, names, acc); }
        }
        ExprKind::BinOp(l, _, r) => { walk_expr(l, names, acc); walk_expr(r, names, acc); }
        ExprKind::UnaryOp(_, e) | ExprKind::Await(e) => walk_expr(e, names, acc),
        ExprKind::Ternary { condition, then_expr, else_expr } => {
            walk_expr(condition, names, acc);
            walk_expr(then_expr, names, acc);
            walk_expr(else_expr, names, acc);
        }
        ExprKind::Subscript(b, i) => { walk_expr(b, names, acc); walk_expr(i, names, acc); }
        ExprKind::Array(elems) => { for e in elems { walk_expr(e, names, acc); } }
        ExprKind::Dict(pairs) => { for (k, v) in pairs { walk_expr(k, names, acc); walk_expr(v, names, acc); } }
        ExprKind::Slice { object, start, stop } => {
            walk_expr(object, names, acc);
            if let Some(s) = start { walk_expr(s, names, acc); }
            if let Some(s) = stop { walk_expr(s, names, acc); }
        }
        ExprKind::Lambda { body, .. } => { for s in body { walk_stmt(s, names, acc); } }
        _ => {}
    }
}

/// Given the set of fields accessed on a variable, guess the Rust type.
/// `is_3d` is true if the enclosing class extends a 3D node.
fn infer_vector_type_from_fields(fields: &HashSet<String>, is_3d: bool) -> Option<&'static str> {
    if fields.contains("w") { return Some("Vector4"); }
    if fields.contains("z") { return Some("Vector3"); }
    if fields.iter().any(|f| matches!(f.as_str(), "r" | "g" | "b" | "a")) { return Some("Color"); }
    if fields.iter().any(|f| matches!(f.as_str(), "x" | "y")) {
        return Some(if is_3d { "Vector3" } else { "Vector2" });
    }
    None
}

// ── Generator ─────────────────────────────────────────────────────────────────

struct Generator<'a> {
    type_map: &'a dyn TypeMap,
    api_map: &'a dyn ApiMap,
    transpile_names: &'a HashSet<String>,
    /// Maps user-defined class name → extends class name. Used to resolve the
    /// Godot built-in base when a user class extends another user class.
    user_class_parents: &'a HashMap<String, String>,
    /// Inferred type of `self` — i.e. `Class(extends_name)` — used to route
    /// implicit self-method calls (e.g. bare `get_node(...)` inside a Node class).
    self_class: Option<InferredType>,
    imports: Vec<String>,
    crate_deps: HashSet<String>,
    /// External (registry) crate deps collected during codegen, e.g. gdext_coroutines.
    external_crate_deps: HashSet<(String, String)>,
    /// Signal names declared in the current file — used to detect own-signal awaits.
    signal_names: HashSet<String>,
    /// Instance field names declared on the class — bare name refs in method bodies
    /// become `self.field` accesses.
    class_field_names: HashSet<String>,
    /// Method names defined on the class — bare call expressions to these become
    /// `self.method(...)` calls.
    class_method_names: HashSet<String>,
    /// Local variable names in the current method scope (parameters + `var` decls).
    /// Local names shadow class fields and must NOT be prefixed with `self.`.
    local_names: HashSet<String>,
    /// Fix C: Godot class names that need explicit `use godot::classes::Xxx;` imports.
    /// Populated by tracking Class() types not in transpile_names.
    godot_class_imports: HashSet<String>,
    /// User-defined enum names declared in this file (must not be imported as Godot classes).
    local_enum_names: HashSet<String>,
    /// @onready fields whose Rust type is Option<Gd<T>> — bare name refs in method bodies
    /// must be unwrapped with `.as_mut().unwrap()` before method calls.
    onready_gd_fields: HashSet<String>,
    /// Constants declared with `preload("res://...")` values. Rust can't call functions in
    /// const context, so these are inlined at use sites as `godot::tools::load::<PackedScene>(path)`.
    preload_consts: HashMap<String, String>,
    pub errors: Vec<CodegenError>,
}

impl<'a> Generator<'a> {
    fn new(
        type_map: &'a dyn TypeMap,
        api_map: &'a dyn ApiMap,
        transpile_names: &'a HashSet<String>,
        user_class_parents: &'a HashMap<String, String>,
        file: &File,
    ) -> Self {
        let self_class = file
            .extends
            .as_ref()
            .map(|s| InferredType::Class(s.value.clone()));
        let signal_names = file.items.iter()
            .filter_map(|item| {
                if let Item::Signal(s) = item {
                    Some(s.name.value.clone())
                } else {
                    None
                }
            })
            .collect();
        let class_field_names = file.items.iter()
            .filter_map(|item| {
                if let Item::ClassVar(v) = item {
                    if !v.is_static { Some(v.name.value.clone()) } else { None }
                } else {
                    None
                }
            })
            .collect();
        let class_method_names = file.items.iter()
            .filter_map(|item| {
                if let Item::Func(f) = item { Some(f.name.value.clone()) } else { None }
            })
            .collect();
        let local_enum_names = file.items.iter()
            .filter_map(|item| {
                if let Item::Enum(e) = item { Some(e.name.value.clone()) } else { None }
            })
            .collect();
        let onready_gd_fields = file.items.iter()
            .filter_map(|item| {
                if let Item::ClassVar(v) = item {
                    let is_onready = v.annotations.iter().any(|a| matches!(a, Annotation::OnReady));
                    let is_gd = matches!(&v.inferred_type, Some(InferredType::Class(_)));
                    if is_onready && is_gd && !v.is_static { Some(v.name.value.clone()) } else { None }
                } else {
                    None
                }
            })
            .collect();
        Generator {
            type_map,
            api_map,
            transpile_names,
            user_class_parents,
            self_class,
            imports: Vec::new(),
            crate_deps: HashSet::new(),
            external_crate_deps: HashSet::new(),
            signal_names,
            class_field_names,
            class_method_names,
            local_names: HashSet::new(),
            godot_class_imports: HashSet::new(),
            local_enum_names,
            onready_gd_fields,
            preload_consts: HashMap::new(),
            errors: Vec::new(),
        }
    }

    fn add_import(&mut self, import: String) {
        if !self.imports.contains(&import) {
            self.imports.push(import);
        }
    }

    /// Resolve the nearest Godot built-in base class for `class_name`.
    /// If `class_name` is already a Godot built-in (not in user_class_parents), return it.
    /// Otherwise walk up via user_class_parents until a built-in is found.
    fn resolve_native_base(&self, class_name: &str) -> String {
        let mut current = class_name.to_string();
        let mut seen = HashSet::new();
        loop {
            if seen.contains(&current) { break; } // cycle guard
            seen.insert(current.clone());
            // If not in user_class_parents, it's a Godot built-in — stop.
            match self.user_class_parents.get(&current) {
                Some(parent) => current = parent.clone(),
                None => break,
            }
        }
        current
    }

    /// Class name of the Godot base (`extends X`) — used for property resolution.
    fn self_class_name(&self) -> Option<&str> {
        match &self.self_class {
            Some(InferredType::Class(c)) => Some(c.as_str()),
            _ => None,
        }
    }

    /// Getter call string (e.g. `"get_velocity()"`) for a self-property, using the
    /// Godot API map. Returns `None` if the property is not found in the API.
    fn prop_getter(&self, prop: &str) -> Option<String> {
        let class = self.self_class_name()?;
        self.api_map.resolve_property_getter(class, prop)
    }

    /// Setter method name (e.g. `"set_velocity"`) for a self-property, using the
    /// Godot API map. Returns `None` if the property is not found or is read-only.
    fn prop_setter(&self, prop: &str) -> Option<String> {
        let class = self.self_class_name()?;
        self.api_map.resolve_property_setter(class, prop)
    }

    // ── Top-level file codegen ─────────────────────────────────────────────────

    fn run(&mut self, file: &File) -> GeneratedSource {
        let class_name = file
            .class_name
            .as_ref()
            .map(|s| s.value.clone())
            .unwrap_or_default();
        let struct_name = if class_name.is_empty() {
            "__GdClass".to_string()
        } else {
            class_name.clone()
        };
        let raw_extends = file
            .extends
            .as_ref()
            .map(|s| s.value.as_str())
            .unwrap_or("RefCounted");
        // If the extends class is a user-defined class (not a Godot built-in), resolve the
        // nearest native Godot base class so gdext can use it as the #[class(base = ...)].
        let base = self.resolve_native_base(raw_extends);
        let base = base.as_str();

        // Fix C: track base class for `use godot::classes::` import
        self.track_godot_class_name(base);

        // Partition items
        let mut fields: Vec<&ClassVar> = Vec::new();
        let mut static_vars: Vec<&ClassVar> = Vec::new();
        let mut virtual_methods: Vec<&Func> = Vec::new();
        let mut public_methods: Vec<&Func> = Vec::new();
        let mut private_methods: Vec<&Func> = Vec::new();
        let mut signals: Vec<&Signal> = Vec::new();
        let mut enums_src: Vec<String> = Vec::new();
        let mut consts: Vec<String> = Vec::new();
        let mut inner_classes: Vec<&InnerClass> = Vec::new();

        // Pre-pass: generate enums and consts (no mutable state needed)
        for item in &file.items {
            match item {
                Item::Enum(e) => {
                    let mut s = format!("\n#[derive(PartialEq, Eq, Clone, Copy, Debug)]\nenum {} {{\n", e.name.value);
                    for variant in &e.variants {
                        if let Some(v) = variant.explicit_value {
                            s.push_str(&format!("    {} = {},\n", variant.name.value, v));
                        } else {
                            s.push_str(&format!("    {},\n", variant.name.value));
                        }
                    }
                    s.push_str("}\n");
                    enums_src.push(s);
                }
                Item::Const(c) => {
                    // Detect `preload("res://...")` — Rust can't call functions in const context.
                    // Record the path and inline it at use sites instead of generating a const.
                    if let ExprKind::Call { callee, args, .. } = &c.value.kind {
                        if let ExprKind::Name(n) = &callee.kind {
                            if n == "preload" {
                                if let Some(path_arg) = args.first() {
                                    let path = self.gen_expr(path_arg);
                                    self.preload_consts.insert(c.name.value.clone(), path);
                                }
                                continue;
                            }
                        }
                    }
                    let val = self.gen_expr(&c.value);
                    let rust_type = match &c.inferred_type {
                        Some(t) => {
                            let s = self.type_map.map_type(t);
                            if s.is_empty() { "Variant".to_string() } else { s }
                        }
                        None => "i64".to_string(),
                    };
                    consts.push(format!("const {}: {rust_type} = {val};\n", c.name.value));
                }
                Item::ClassVar(v) => {
                    if v.is_static {
                        static_vars.push(v);
                    } else {
                        fields.push(v);
                    }
                }
                Item::Func(f) => {
                    if f.is_virtual {
                        virtual_methods.push(f);
                    } else if f.name.value.starts_with('_') {
                        private_methods.push(f);
                    } else {
                        public_methods.push(f);
                    }
                }
                Item::Signal(s) => signals.push(s),
                Item::InnerClass(ic) => inner_classes.push(ic),
            }
        }

        // Always import godot prelude
        self.add_import("use godot::prelude::*;".to_string());

        let mut out = String::new();

        // ── Static vars (top-level statics) ───────────────────────────────────
        for sv in &static_vars {
            let sv_code = self.gen_static_var(sv);
            out.push_str(&sv_code);
        }

        // ── Class-level annotation comments ───────────────────────────────────
        if file.is_abstract {
            out.push_str("// @abstract: this class is abstract; implement abstract methods manually\n");
        }
        if file.is_static_unload {
            out.push_str("// @static_unload: static storage cleanup not directly supported in gdext\n");
        }

        // ── Struct definition ──────────────────────────────────────────────────
        // Determine whether the virtual trait impl block will be emitted.
        // (Mirrors the condition at the impl-block emission site below.)
        // If no impl block is emitted, gdext requires `, init` in the class attribute.
        let has_any_methods_pre = !virtual_methods.is_empty()
            || !public_methods.is_empty()
            || !private_methods.is_empty();
        let fields_with_defaults_pre: bool = fields.iter()
            .filter(|f| !is_onready(f))
            .any(|f| f.default_value.is_some());
        // onready_stmts not yet computed here, but any onready field implies we'll
        // emit the impl block, so check for onready fields directly.
        let has_onready_fields = fields.iter().any(|f| f.annotations.iter().any(|a| matches!(a, Annotation::OnReady)));
        let will_emit_virtual_impl = !virtual_methods.is_empty()
            || !has_any_methods_pre
            || fields_with_defaults_pre
            || has_onready_fields;
        let class_attr = if file.is_tool {
            if will_emit_virtual_impl {
                format!("#[class(tool, base = {base})]")
            } else {
                format!("#[class(tool, base = {base}, init)]")
            }
        } else if will_emit_virtual_impl {
            format!("#[class(base = {base})]")
        } else {
            format!("#[class(base = {base}, init)]")
        };
        out.push_str(&format!(
            "#[derive(GodotClass)]\n{class_attr}\npub struct {struct_name} {{\n    #[base]\n    base: Base<{base}>,\n"
        ));
        for field in &fields {
            let field_code = self.gen_field(field);
            out.push_str(&field_code);
        }
        out.push_str("}\n");

        // ── Enums (top-level) ──────────────────────────────────────────────────
        for e in &enums_src {
            out.push_str(e);
        }

        // ── Module-level constants ─────────────────────────────────────────────
        for c in &consts {
            out.push_str(c);
        }

        // ── Onready fields ─────────────────────────────────────────────────────
        let onready_fields: Vec<&ClassVar> = fields.iter()
            .filter(|f| f.annotations.iter().any(|a| matches!(a, Annotation::OnReady)))
            .copied()
            .collect();

        let onready_stmts: Vec<String> = onready_fields.iter().filter_map(|f| {
            let is_gd = matches!(&f.inferred_type, Some(InferredType::Class(_)));

            // Extract (node_path, type_name) from a GetNode or `$path as TypeName` expression.
            fn extract_get_node(e: &Expr, fallback_type: &Option<InferredType>, type_hint: &Option<crate::ast::TypeExpr>) -> Option<(String, String)> {
                match &e.kind {
                    ExprKind::GetNode(path) => {
                        let type_name = match fallback_type {
                            Some(InferredType::Class(name)) => name.clone(),
                            _ => type_hint.as_ref().map(|t| t.name().to_string()).unwrap_or("Node".to_string()),
                        };
                        Some((path.value.clone(), type_name))
                    }
                    ExprKind::BinOp(lhs, BinOp::As, rhs) => {
                        if let ExprKind::GetNode(path) = &lhs.kind {
                            let type_name = match &rhs.kind {
                                ExprKind::Name(n) => n.clone(),
                                _ => match fallback_type {
                                    Some(InferredType::Class(name)) => name.clone(),
                                    _ => type_hint.as_ref().map(|t| t.name().to_string()).unwrap_or("Node".to_string()),
                                },
                            };
                            Some((path.value.clone(), type_name))
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            }

            match &f.default_value {
                Some(e) => {
                    if let Some((path, type_name)) = extract_get_node(e, &f.inferred_type, &f.type_hint) {
                        self.track_godot_class_name(&type_name);
                        Some(format!("self.{} = Some(self.base().get_node_as::<{type_name}>(\"{}\"))", f.name.value, path))
                    } else if !is_gd {
                        // Primitive @onready with a non-path default (e.g. ProjectSettings.get(...))
                        let expr_type = e.inferred_type.clone();
                        let e = e.clone();
                        let val = self.gen_expr(&e);
                        // When the expression returns Variant but the field is a known primitive,
                        // add a type-safe conversion.
                        let val = match (&f.inferred_type, &expr_type) {
                            (Some(InferredType::Int), Some(InferredType::Variant) | None) =>
                                format!("{val}.try_to::<i64>().unwrap_or_default()"),
                            (Some(InferredType::Float), Some(InferredType::Variant) | None) =>
                                format!("{val}.try_to::<f64>().unwrap_or_default()"),
                            (Some(InferredType::Bool), Some(InferredType::Variant) | None) =>
                                format!("{val}.try_to::<bool>().unwrap_or_default()"),
                            _ => val,
                        };
                        Some(format!("self.{} = {val}", f.name.value))
                    } else {
                        // Gd<T> with a non-GetNode default — leave as None
                        Some(format!("self.{} = None", f.name.value))
                    }
                }
                None if is_gd => Some(format!("self.{} = None", f.name.value)),
                None => None, // primitive without default: already Default::default() from init
            }
        }).collect();

        let has_ready = virtual_methods.iter().any(|f| f.name.value == "_ready");

        // ── Virtual trait impl ─────────────────────────────────────────────────
        // Emit when there are virtual methods OR when the class has no methods
        // at all (still needs the impl block for a well-formed gdext class).
        let has_any_methods = !virtual_methods.is_empty()
            || !public_methods.is_empty()
            || !private_methods.is_empty();
        let fields_with_defaults: bool = fields.iter().filter(|f| !is_onready(f)).any(|f| f.default_value.is_some());
        if !virtual_methods.is_empty() || !has_any_methods || fields_with_defaults || !onready_stmts.is_empty() {
            let raw_trait = virtual_methods
                .first()
                .and_then(|f| f.virtual_trait.as_deref())
                .unwrap_or(&format!("I{base}"))
                .to_string();
            // If the trait name refers to a user-defined class (e.g. IGame when Game extends Node),
            // resolve it to the native Godot base trait instead (e.g. INode).
            let trait_name = if raw_trait.starts_with('I') {
                let trait_class = &raw_trait[1..]; // strip leading 'I'
                if self.transpile_names.contains(trait_class) {
                    format!("I{base}")
                } else {
                    raw_trait
                }
            } else {
                raw_trait
            };
            // Track the I-trait for `use godot::classes::IXxx;` import
            self.track_godot_class_name(&trait_name);
            out.push_str(&format!("\n#[godot_api]\nimpl {trait_name} for {struct_name} {{\n"));
            // fn init() — always emit; gdext requires explicit init for all registered classes.
            // Onready fields are included as `None` (they're assigned in fn ready()).
            {
                let all_fields: Vec<&ClassVar> = fields.iter().copied().collect();
                let init_str = self.gen_init(base, &all_fields);
                out.push_str(&init_str);
            }
            // Synthesize ready() if there are onready stmts but no existing _ready
            if !onready_stmts.is_empty() && !has_ready {
                out.push_str("    fn ready(&mut self) {\n");
                for stmt in &onready_stmts {
                    out.push_str(&format!("        {stmt};\n"));
                }
                out.push_str("    }\n");
            }
            // Collect method strings first to avoid borrow issues
            let method_strs: Vec<String> = virtual_methods
                .iter()
                .map(|f| {
                    if f.name.value == "_ready" && !onready_stmts.is_empty() {
                        self.gen_virtual_method_with_prepend(f, &onready_stmts)
                    } else {
                        self.gen_virtual_method(f)
                    }
                })
                .collect();
            for s in method_strs {
                out.push_str(&s);
            }
            out.push_str("}\n");
        }

        // ── Collect property accessor methods ─────────────────────────────────
        let property_fields: Vec<&ClassVar> = fields.iter()
            .filter(|f| f.getter.is_some() || f.setter.is_some())
            .copied()
            .collect();
        let property_method_strs: Vec<String> = property_fields.iter()
            .flat_map(|f| self.gen_property_methods(f))
            .collect();

        // ── Godot API impl (signals + public methods + consts + property accessors) ─
        // ── Single #[godot_api] impl block (signals + public + private + consts) ─
        // Fix D: all non-virtual methods that Godot may see must be in one
        // #[godot_api] block — gdext forbids multiple #[godot_api] impls per type.
        let has_godot_api = !signals.is_empty() || !public_methods.is_empty()
            || !property_method_strs.is_empty()
            || !private_methods.is_empty();
        if has_godot_api {
            out.push_str(&format!("\n#[godot_api]\nimpl {struct_name} {{\n"));
            for signal in &signals {
                let sig_code = self.gen_signal(signal);
                out.push_str(&sig_code);
            }
            let pub_strs: Vec<String> = public_methods
                .iter()
                .map(|f| self.gen_public_method(f))
                .collect();
            for s in pub_strs {
                out.push_str(&s);
            }
            for pm in &property_method_strs {
                out.push_str(pm);
            }
            let priv_strs: Vec<String> = private_methods
                .iter()
                .map(|f| self.gen_private_method(f))
                .collect();
            for s in priv_strs {
                out.push_str(&s);
            }
            out.push_str("}\n");
        }

        // ── Inner classes ──────────────────────────────────────────────────────
        for ic in &inner_classes {
            let ic_code = self.gen_inner_class(ic);
            out.push_str(&ic_code);
        }

        // Fix C: emit `use godot::classes::Xxx;` for all tracked non-prelude Godot classes.
        let mut godot_imports: Vec<String> = self.godot_class_imports.iter().cloned().collect();
        godot_imports.sort();
        for class in &godot_imports {
            self.add_import(format!("use godot::classes::{class};"));
        }

        // Emit `use {crate_name}::{ClassName};` for user classes in the transpile set.
        let mut user_class_imports: Vec<String> = self.crate_deps.iter().cloned().collect();
        user_class_imports.sort();
        for class_name in &user_class_imports {
            let crate_name = class_name.to_lowercase();
            self.add_import(format!("use {crate_name}::{class_name};"));
        }

        GeneratedSource {
            class_name,
            source: out,
            imports: self.imports.clone(),
            crate_deps: self.crate_deps.iter().cloned().collect(),
            external_crate_deps: self.external_crate_deps.iter().cloned().collect(),
        }
    }

    // ── Field codegen ──────────────────────────────────────────────────────────

    fn gen_field(&mut self, field: &ClassVar) -> String {
        let inferred_type = match &field.inferred_type {
            Some(t) => t.clone(),
            None => {
                self.errors.push(CodegenError::UnannotatedNode {
                    description: format!("missing inferred type on field '{}'", field.name.value),
                    span: field.span.clone(),
                });
                return String::new();
            }
        };

        // Track class field types: crate_deps for user classes, godot_class_imports for others
        self.track_class_dep(&inferred_type);

        let is_onready = field.annotations.iter().any(|a| matches!(a, Annotation::OnReady));
        let rust_type_raw = self.type_map.map_type(&inferred_type);
        // @onready Gd<T>: TypeInferrer doesn't wrap these in Optional, so we wrap here.
        // @export Gd<T>: TypeInferrer already wraps as Optional(Class(T)) → map_type gives Option<Gd<T>>.
        // Only wrap in Option<> for Gd<T> node references, not for primitives (i64, f64, bool, etc.)
        let rust_type = if is_onready && rust_type_raw.starts_with("Gd<") {
            format!("Option<{rust_type_raw}>")
        } else {
            rust_type_raw
        };
        let mut out = String::new();

        for ann in &field.annotations {
            match ann {
                Annotation::Export
                | Annotation::ExportRange { .. }
                | Annotation::ExportEnum { .. }
                | Annotation::ExportFlags(_)
                | Annotation::ExportMultiline
                | Annotation::ExportPlaceholder(_)
                | Annotation::ExportFile
                | Annotation::ExportDir
                | Annotation::ExportGlobalFile
                | Annotation::ExportGlobalDir => {
                    out.push_str("    #[export]\n");
                }
                Annotation::ExportGroup(name) => {
                    out.push_str(&format!("    // #[export(group = \"{name}\")]\n"));
                }
                Annotation::ExportSubgroup(name) => {
                    out.push_str(&format!("    // #[export(subgroup = \"{name}\")]\n"));
                }
                Annotation::OnReady => {
                    // OnReady fields are initialized in ready(), not via #[onready]
                }
                _ => {}
            }
        }

        // Emit #[var(get = ..., set = ...)] attribute when property accessor blocks are present
        let has_getter = field.getter.is_some();
        let has_setter = field.setter.is_some();
        if has_getter || has_setter {
            let fn_name = &field.name.value;
            let attr = match (has_getter, has_setter) {
                (true, true)  => format!("    #[var(get = get_{fn_name}, set = set_{fn_name})]\n"),
                (true, false) => format!("    #[var(get = get_{fn_name})]\n"),
                (false, true) => format!("    #[var(set = set_{fn_name})]\n"),
                (false, false) => unreachable!(),
            };
            out.push_str(&attr);
        }

        out.push_str(&format!("    pub {}: {},\n", field.name.value, rust_type));

        // Lambda field defaults are valid — gen_expr handles them via Callable::from_fn

        out
    }

    // ── Property accessor codegen ──────────────────────────────────────────────

    fn gen_property_methods(&mut self, field: &ClassVar) -> Vec<String> {
        let mut methods = Vec::new();
        let field_name = &field.name.value;
        let rust_type = match &field.inferred_type {
            Some(t) => {
                let s = self.type_map.map_type(t);
                if s.is_empty() { "Variant".to_string() } else { s }
            }
            None => match &field.type_hint {
                Some(th) => self.map_type_name(th.name()),
                None => "Variant".to_string(),
            },
        };

        if let Some(getter_body) = &field.getter {
            let body_stmts: Vec<String> = getter_body.iter()
                .map(|s| {
                    let gs = self.gen_stmt(s);
                    if !gs.is_empty() { format!("        {gs};") } else { String::new() }
                })
                .filter(|s| !s.is_empty())
                .collect();
            let body_str = if body_stmts.is_empty() {
                "{}".to_string()
            } else {
                format!("{{\n{}\n    }}", body_stmts.join("\n"))
            };
            methods.push(format!(
                "    #[func]\n    pub fn get_{field_name}(&self) -> {rust_type} {body_str}\n"
            ));
        }

        if let Some((param_name, setter_body)) = &field.setter {
            let body_stmts: Vec<String> = setter_body.iter()
                .map(|s| {
                    let gs = self.gen_stmt(s);
                    if !gs.is_empty() { format!("        {gs};") } else { String::new() }
                })
                .filter(|s| !s.is_empty())
                .collect();
            let body_str = if body_stmts.is_empty() {
                "{}".to_string()
            } else {
                format!("{{\n{}\n    }}", body_stmts.join("\n"))
            };
            methods.push(format!(
                "    #[func]\n    pub fn set_{field_name}(&mut self, {param_name}: {rust_type}) {body_str}\n"
            ));
        }

        methods
    }

    // ── Init codegen ───────────────────────────────────────────────────────────

    fn gen_init(&mut self, base: &str, fields: &[&ClassVar]) -> String {
        let mut out = format!("    fn init(base: Base<{base}>) -> Self {{\n        Self {{\n            base,\n");
        for field in fields {
            let value = if is_onready(field) {
                // @onready Gd<T> fields start as None; primitives use Default::default()
                if matches!(&field.inferred_type, Some(InferredType::Class(_))) {
                    "None".to_string()
                } else {
                    "Default::default()".to_string()
                }
            } else {
                match &field.default_value {
                    Some(e) => {
                        let expr_type = e.inferred_type.clone();
                        let e = e.clone();
                        let val = self.gen_expr(&e);
                        // Coerce Variant-returning expressions when the field has a concrete type.
                        match (&field.inferred_type, &expr_type) {
                            (Some(InferredType::Int), Some(InferredType::Variant) | None) =>
                                format!("{val}.try_to::<i64>().unwrap_or_default()"),
                            (Some(InferredType::Float), Some(InferredType::Variant) | None) =>
                                format!("{val}.try_to::<f64>().unwrap_or_default()"),
                            (Some(InferredType::Bool), Some(InferredType::Variant) | None) =>
                                format!("{val}.try_to::<bool>().unwrap_or_default()"),
                            // GdString field with a &str/empty-string default: wrap in GString.
                            (Some(InferredType::GdString), _) if val.starts_with('"') => {
                                if val == "\"\"" {
                                    "GString::new()".to_string()
                                } else {
                                    format!("GString::from({val})")
                                }
                            }
                            _ => val,
                        }
                    }
                    None => {
                        // Gd<T> fields don't implement Default; use T::new_gd() instead.
                        // Optional(Class(T)) means @export or null-default — init as None.
                        match field.inferred_type.as_ref() {
                            Some(InferredType::Class(class_name)) => {
                                self.track_godot_class_name(class_name);
                                format!("{class_name}::new_gd()")
                            }
                            Some(InferredType::Optional(_)) => "None".to_string(),
                            _ => "Default::default()".to_string(),
                        }
                    }
                }
            };
            out.push_str(&format!("            {}: {value},\n", field.name.value));
        }
        out.push_str("        }\n    }\n");
        out
    }

    // ── Signal codegen ─────────────────────────────────────────────────────────

    fn gen_signal(&mut self, signal: &Signal) -> String {
        let name = &signal.name.value;
        let params = signal
            .params
            .iter()
            .map(|p| {
                let rust_type = match &p.inferred_type {
                    Some(t) => self.type_map.map_type(t),
                    None => match &p.type_hint {
                        Some(th) => self.map_type_name(th.name()),
                        None => "Variant".to_string(),
                    },
                };
                format!("{}: {}", p.name.value, rust_type)
            })
            .collect::<Vec<_>>()
            .join(", ");

        format!("    #[signal]\n    fn {name}({params});\n")
    }

    // ── Method codegen ─────────────────────────────────────────────────────────

    fn method_params(&mut self, func: &Func, include_self: bool) -> String {
        let mut parts = Vec::new();
        if include_self {
            parts.push("&mut self".to_string());
        }
        for p in &func.params {
            let rust_type = match &p.inferred_type {
                Some(t) => {
                    self.track_class_dep(t);
                    self.type_map.map_type(t)
                }
                None => match &p.type_hint {
                    Some(th) => self.map_type_name(th.name()),
                    None => "Variant".to_string(),
                },
            };
            parts.push(format!("{}: {}", p.name.value, rust_type));
        }
        parts.join(", ")
    }

    fn method_return(&mut self, func: &Func) -> String {
        match &func.inferred_return_type {
            Some(InferredType::Void) | None => String::new(),
            Some(t) => {
                self.track_class_dep(t);
                let s = self.type_map.map_type(t);
                if s.is_empty() { String::new() } else { format!(" -> {s}") }
            }
        }
    }

    fn method_body(&mut self, func: &Func) -> String {
        if func.body.is_empty() {
            return "{}".to_string();
        }
        // Save outer scope; add parameters to local scope so they shadow class fields.
        let saved_locals = std::mem::take(&mut self.local_names);
        for p in &func.params {
            self.local_names.insert(p.name.value.clone());
        }
        let mut body = String::from("{\n");
        // Emit shadow casts for untyped (Variant) params that are accessed as vector types.
        let variant_params: HashSet<String> = func.params.iter()
            .filter(|p| matches!(
                p.inferred_type.as_ref().unwrap_or(&InferredType::Variant),
                InferredType::Variant
            ) && p.type_hint.is_none())
            .map(|p| p.name.value.clone())
            .collect();
        if !variant_params.is_empty() {
            let is_3d = matches!(&self.self_class, Some(InferredType::Class(c)) if c.ends_with("3D"));
            let field_uses = collect_field_accesses(&func.body, &variant_params);
            let mut sorted_params: Vec<&String> = field_uses.keys().collect();
            sorted_params.sort();
            for param in sorted_params {
                if let Some(rust_type) = infer_vector_type_from_fields(&field_uses[param], is_3d) {
                    body.push_str(&format!("        let {param} = {param}.to::<{rust_type}>();\n"));
                }
            }
        }
        for stmt in &func.body {
            let s = self.gen_stmt(stmt);
            if !s.is_empty() {
                body.push_str(&format!("        {s};\n"));
            }
        }
        body.push_str("    }");
        self.local_names = saved_locals;
        body
    }

    /// Generate the parameter list for a virtual (I-trait) method, overriding
    /// inferred `Variant` types with the known gdext trait signatures.
    /// Overrides are positional (by index) because GDScript may prefix names with `_`.
    fn virtual_method_params(&mut self, func: &Func) -> String {
        // Known gdext I-trait method signatures: (method_name_no_underscore, [rust_type_per_param])
        let overrides: &[(&str, &[&str])] = &[
            ("process",             &["f64"]),
            ("physics_process",     &["f64"]),
            ("input",               &["Gd<InputEvent>"]),
            ("unhandled_input",     &["Gd<InputEvent>"]),
            ("unhandled_key_input", &["Gd<InputEvent>"]),
        ];
        let method_key = func.name.value.trim_start_matches('_');
        let forced_types: &[&str] = overrides
            .iter()
            .find(|(m, _)| *m == method_key)
            .map(|(_, types)| *types)
            .unwrap_or(&[]);

        let mut parts = vec!["&mut self".to_string()];
        for (idx, p) in func.params.iter().enumerate() {
            // Apply positional override if present
            if let Some(&forced_type) = forced_types.get(idx) {
                if forced_type.contains("InputEvent") {
                    self.track_godot_class_name("InputEvent");
                }
                parts.push(format!("{}: {}", p.name.value, forced_type));
                continue;
            }
            let rust_type = match &p.inferred_type {
                Some(t) => {
                    self.track_class_dep(t);
                    self.type_map.map_type(t)
                }
                None => match &p.type_hint {
                    Some(th) => self.map_type_name(th.name()),
                    None => "Variant".to_string(),
                },
            };
            parts.push(format!("{}: {}", p.name.value, rust_type));
        }
        parts.join(", ")
    }

    fn gen_virtual_method(&mut self, func: &Func) -> String {
        let name = func.name.value.trim_start_matches('_');
        let params = self.virtual_method_params(func);
        let ret = self.method_return(func);
        let body = self.method_body(func);
        let mut out = String::new();
        if func.is_coroutine {
            out.push_str("    #[coroutine]\n");
            if body_contains_call_to(&func.body, &func.name.value) {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: format!("recursive coroutine '{}' may not behave as expected", func.name.value),
                    span: func.span.clone(),
                });
            }
        }
        out.push_str(&format!("    fn {name}({params}){ret} {body}\n"));
        out
    }

    fn gen_virtual_method_with_prepend(&mut self, func: &Func, prepend: &[String]) -> String {
        let name = func.name.value.trim_start_matches('_');
        let params = self.virtual_method_params(func);
        let ret = self.method_return(func);
        let mut out = String::new();
        if func.is_coroutine {
            out.push_str("    #[coroutine]\n");
            if body_contains_call_to(&func.body, &func.name.value) {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: format!("recursive coroutine '{}' may not behave as expected", func.name.value),
                    span: func.span.clone(),
                });
            }
        }
        let saved_locals = std::mem::take(&mut self.local_names);
        for p in &func.params {
            self.local_names.insert(p.name.value.clone());
        }
        let mut body = String::from("{\n");
        for stmt in prepend {
            body.push_str(&format!("        {stmt};\n"));
        }
        for stmt in &func.body {
            let s = self.gen_stmt(stmt);
            if !s.is_empty() {
                body.push_str(&format!("        {s};\n"));
            }
        }
        body.push_str("    }");
        self.local_names = saved_locals;
        out.push_str(&format!("    fn {name}({params}){ret} {body}\n"));
        out
    }

    fn gen_public_method(&mut self, func: &Func) -> String {
        let name = &func.name.value;
        let include_self = !func.is_static;
        let params = self.method_params(func, include_self);
        let ret = self.method_return(func);
        let body = self.method_body(func);
        let mut out = String::new();
        if func.is_coroutine {
            out.push_str("    #[coroutine]\n");
            if body_contains_call_to(&func.body, name) {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: format!("recursive coroutine '{}' may not behave as expected", name),
                    span: func.span.clone(),
                });
            }
        }
        out.push_str("    #[func]\n");
        out.push_str(&format!("    pub fn {name}({params}){ret} {body}\n"));
        out
    }

    fn gen_private_method(&mut self, func: &Func) -> String {
        let name = &func.name.value;
        let include_self = !func.is_static;
        let params = self.method_params(func, include_self);
        let ret = self.method_return(func);
        let body = self.method_body(func);
        let mut out = String::new();
        if func.is_coroutine {
            out.push_str("    #[coroutine]\n");
            if body_contains_call_to(&func.body, name) {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: format!("recursive coroutine '{}' may not behave as expected", name),
                    span: func.span.clone(),
                });
            }
        }
        out.push_str(&format!("    fn {name}({params}){ret} {body}\n"));
        out
    }

    // ── Statement codegen ──────────────────────────────────────────────────────

    fn gen_stmt(&mut self, stmt: &Stmt) -> String {
        match &stmt.kind {
            StmtKind::Pass => String::new(),
            StmtKind::Break => "break".to_string(),
            StmtKind::Continue => "continue".to_string(),
            StmtKind::Breakpoint => {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: "breakpoint is not supported in Rust".to_string(),
                    span: stmt.span.clone(),
                });
                "// breakpoint".to_string()
            }
            StmtKind::Assert { condition, message } => {
                let cond = self.gen_expr(condition);
                match message {
                    None => format!("assert!({cond})"),
                    Some(msg) => {
                        let msg_str = self.gen_expr(msg);
                        format!("assert!({cond}, {msg_str})")
                    }
                }
            }
            StmtKind::Return(None) => "return".to_string(),
            StmtKind::Return(Some(e)) => format!("return {}", self.gen_expr(e)),
            StmtKind::ExprStmt(e) => self.gen_expr(e),
            StmtKind::VarDecl(vd) => {
                // Register local variable so it shadows any same-named class field.
                self.local_names.insert(vd.name.value.clone());
                // Track Godot class names referenced in type annotations.
                if let Some(ty) = &vd.inferred_type {
                    self.track_class_dep(ty);
                }
                let init = vd
                    .initializer
                    .as_ref()
                    .map(|e| format!(" = {}", self.gen_expr(e)))
                    .unwrap_or_default();
                // GDScript locals are always mutable; emit `let mut` unconditionally.
                format!("let mut {}{}", vd.name.value, init)
            }
            StmtKind::Assign(a) => {
                // Inherited base-class property assignment → setter call
                if let ExprKind::Name(n) = &a.target.kind {
                    if !self.class_field_names.contains(n.as_str())
                        && !self.local_names.contains(n.as_str())
                    {
                        if let Some(setter) = self.prop_setter(n.as_str()) {
                            let val = self.gen_expr(&a.value);
                            // For string setters (e.g. set_text): the value may be a
                            // Rust `String` (from format!) while set_text takes
                            // `impl AsArg<GString>`. Use a block to pre-compute the
                            // string, then pass `.as_str()` so `&str: AsArg<GString>` applies.
                            // This also avoids the self-borrow conflict (self.field read
                            // inside self.base_mut() call chain).
                            let needs_str_block = setter == "set_text";
                            if needs_str_block {
                                return format!(
                                    "{{ let _t = {val}; self.base_mut().{setter}(_t.as_str()) }}"
                                );
                            }
                            // If the value borrows self.base() or any self.field via as_mut(),
                            // extract to a temp to avoid conflict with self.base_mut().
                            if val.contains("self.base()") || val.contains(".as_mut()") {
                                return format!("{{ let _t = {val}; self.base_mut().{setter}(_t) }}");
                            }
                            return format!("self.base_mut().{setter}({val})");
                        }
                    }
                }
                // SceneTree property assignment: get_tree().paused = v → .set_pause(v)
                // Also handles variables typed as Gd<SceneTree>: tree.paused = v
                if let ExprKind::Attribute(recv, field) = &a.target.kind {
                    let recv_is_scene_tree = is_get_tree_call(recv)
                        || matches!(recv.inferred_type.as_ref(), Some(InferredType::Class(c)) if c == "SceneTree");
                    if recv_is_scene_tree && field.value == "paused" {
                        let recv_str = self.gen_expr(recv);
                        let val = self.gen_expr(&a.value);
                        // Avoid borrow conflict: `tree.set_pause(!tree.is_paused())` fails
                        // because both arms borrow `tree`. Extract value to a temp first.
                        if val.contains(&recv_str) {
                            return format!("{{ let _paused = {val}; {recv_str}.set_pause(_paused) }}");
                        }
                        return format!("{recv_str}.set_pause({val})");
                    }
                }
                // Inherited property component assignment: `velocity.x = expr` →
                // `{ let mut _v = self.base().get_velocity(); _v.x = expr as f32; self.base_mut().set_velocity(_v) }`
                if let ExprKind::Attribute(base_expr, field) = &a.target.kind {
                    if let ExprKind::Name(prop_name) = &base_expr.kind {
                        if !self.class_field_names.contains(prop_name.as_str())
                            && !self.local_names.contains(prop_name.as_str())
                        {
                            if let (Some(getter), Some(setter)) = (
                                self.prop_getter(prop_name.as_str()),
                                self.prop_setter(prop_name.as_str()),
                            ) {
                                let val = self.gen_expr(&a.value);
                                let field_name = &field.value;
                                let float_field = matches!(
                                    field_name.as_str(), "x" | "y" | "z" | "w" | "r" | "g" | "b" | "a"
                                );
                                let rhs = if float_field { format!("({val}) as f32") } else { val };
                                return format!(
                                    "{{ let mut _v = self.base().{getter}; _v.{field_name} = {rhs}; self.base_mut().{setter}(_v) }}"
                                );
                            }
                        }
                    }
                }
                // Gd<T> property component assignment: `node.prop.x = v` →
                // `{ let mut _v = node.get_prop(); _v.x = v as f32; node.set_prop(_v) }`
                // Handles e.g. `sprite.scale.x = 1.0` where scale is a Vector2 property.
                if let ExprKind::Attribute(inner_expr, component_field) = &a.target.kind {
                    if let ExprKind::Attribute(inner_recv, prop_name) = &inner_expr.kind {
                        if let Some(InferredType::Class(class_name)) = &inner_recv.inferred_type {
                            if !self.transpile_names.contains(class_name.as_str()) {
                                if let (Some(getter), Some(setter)) = (
                                    self.api_map.resolve_property_getter(class_name, &prop_name.value),
                                    self.api_map.resolve_property_setter(class_name, &prop_name.value),
                                ) {
                                    let recv_str = self.gen_expr(inner_recv);
                                    let val = self.gen_expr(&a.value);
                                    let field_name = &component_field.value;
                                    let float_field = matches!(
                                        field_name.as_str(), "x" | "y" | "z" | "w" | "r" | "g" | "b" | "a"
                                    );
                                    let rhs = if float_field { format!("({val}) as f32") } else { val };
                                    return format!(
                                        "{{ let mut _v = {recv_str}.{getter}; _v.{field_name} = {rhs}; {recv_str}.{setter}(_v) }}"
                                    );
                                }
                            }
                        }
                    }
                }
                // Gd<T> property assignment on Godot classes AND user classes: use setter method convention.
                // e.g. `gd_node.sky_mode = v` → `gd_node.set_sky_mode(v)`
                // User classes (in transpile_names) also inherit Godot properties accessed via Gd<T>,
                // so they need the same setter pattern (e.g. bullet.global_position = v → set_global_position).
                if let ExprKind::Attribute(recv, field) = &a.target.kind {
                    if let Some(recv_type @ InferredType::Class(class_name)) = &recv.inferred_type {
                        {
                            let recv_str = self.gen_expr(recv);
                            let val_raw = self.gen_expr(&a.value);
                            // Godot numeric properties often use f32 in gdext; coerce Int and Float.
                            // Wrap in parens to avoid operator-precedence issues with `as`.
                            let val = match a.value.inferred_type.as_ref() {
                                Some(InferredType::Int) | Some(InferredType::Float) => {
                                    format!("({val_raw}) as f32")
                                }
                                _ => val_raw,
                            };
                            // Allow backend to override specific properties (e.g. Light3D.light_energy).
                            if let Some(overridden) = self.api_map.map_property_setter(
                                recv_type, &field.value, &recv_str, &val,
                            ) {
                                // The backend mapping may need a module import (e.g. light_3d).
                                if overridden.contains("light_3d::") {
                                    self.add_import("use godot::classes::light_3d;".to_string());
                                }
                                return overridden;
                            }
                            let setter = self.api_map
                                .resolve_property_setter(class_name, &field.value)
                                .unwrap_or_else(|| format!("set_{}", field.value));
                            return format!("{recv_str}.{setter}({val})");
                        }
                    }
                }
                {
                    let target_str = self.gen_expr(&a.target);
                    let val_raw = self.gen_expr(&a.value);
                    // GdString target + &str literal value: wrap in GString::from.
                    if matches!(a.target.inferred_type, Some(InferredType::GdString))
                        && matches!(&a.value.kind, ExprKind::StringLit(_))
                    {
                        return format!("{target_str} = GString::from({val_raw})");
                    }
                    format!("{target_str} = {val_raw}")
                }
            }
            StmtKind::ChainedAssign { targets, value } => {
                // Unroll `a = b = value` into sequential assignments.
                // Emit last target first so earlier targets can copy from it.
                let val_str = self.gen_expr(value);
                // Assign the value to each target left-to-right; simple unroll.
                let parts: Vec<String> = targets.iter()
                    .map(|t| format!("{} = {}", self.gen_expr(t), val_str))
                    .collect();
                parts.join("; ")
            }
            StmtKind::AugAssign(a) => {
                let bin_op = match a.op {
                    AugAssignOp::Add => "+",
                    AugAssignOp::Sub => "-",
                    AugAssignOp::Mul => "*",
                    AugAssignOp::Div => "/",
                    AugAssignOp::Mod => "%",
                    AugAssignOp::BitAnd => "&",
                    AugAssignOp::BitOr => "|",
                    AugAssignOp::BitXor => "^",
                    AugAssignOp::Shl => "<<",
                    AugAssignOp::Shr => ">>",
                };
                // Inherited base-class property: `prop OP= val` →
                // `self.base_mut().set_prop(self.base().get_prop() OP val)`
                if let ExprKind::Name(n) = &a.target.kind {
                    if !self.class_field_names.contains(n.as_str())
                        && !self.local_names.contains(n.as_str())
                    {
                        if let (Some(getter), Some(setter)) = (
                            self.prop_getter(n.as_str()),
                            self.prop_setter(n.as_str()),
                        ) {
                            let val = self.gen_expr(&a.value);
                            return format!(
                                "self.base_mut().{setter}(self.base().{getter} {bin_op} {val})"
                            );
                        }
                    }
                }
                // Inherited property component: `velocity.y += expr` →
                // `{ let mut _v = self.base().get_velocity(); _v.y += expr as f32; self.base_mut().set_velocity(_v) }`
                if let ExprKind::Attribute(base_expr, field) = &a.target.kind {
                    if let ExprKind::Name(prop_name) = &base_expr.kind {
                        if !self.class_field_names.contains(prop_name.as_str())
                            && !self.local_names.contains(prop_name.as_str())
                        {
                            if let (Some(getter), Some(setter)) = (
                                self.prop_getter(prop_name.as_str()),
                                self.prop_setter(prop_name.as_str()),
                            ) {
                                let val = self.gen_expr(&a.value);
                                let field_name = &field.value;
                                let float_field = matches!(
                                    field_name.as_str(), "x" | "y" | "z" | "w" | "r" | "g" | "b" | "a"
                                );
                                let rhs = if float_field {
                                    // Integer literal: append `.0`; otherwise cast to f32
                                    if matches!(a.value.kind, ExprKind::IntLit(_)) {
                                        format!("{val}.0")
                                    } else {
                                        format!("({val}) as f32")
                                    }
                                } else {
                                    val
                                };
                                return format!(
                                    "{{ let mut _v = self.base().{getter}; _v.{field_name} {bin_op}= {rhs}; self.base_mut().{setter}(_v) }}"
                                );
                            }
                        }
                    }
                }
                let aug_op = format!("{bin_op}=");
                let target_str = self.gen_expr(&a.target);
                let mut val_str = self.gen_expr(&a.value);
                // Coerce integer literals to float when target is a vector/color component
                // (e.g. `direction.x += 1` where direction.x: f32 needs `1.0`).
                let target_is_float_field = if let ExprKind::Attribute(_, field) = &a.target.kind {
                    matches!(field.value.as_str(), "x" | "y" | "z" | "w" | "r" | "g" | "b" | "a")
                } else {
                    false
                };
                let value_is_int = matches!(
                    a.value.inferred_type,
                    Some(InferredType::Int)
                );
                if target_is_float_field && value_is_int {
                    // Integer literal → append `.0` suffix; expression → cast with `as f32`
                    if matches!(a.value.kind, ExprKind::IntLit(_)) {
                        val_str = format!("{val_str}.0");
                    } else {
                        val_str = format!("({val_str}) as f32");
                    }
                }
                // GdString += something: GString doesn't impl AddAssign; use format!.
                if bin_op == "+" && matches!(a.target.inferred_type, Some(InferredType::GdString)) {
                    return format!("{target_str} = GString::from(format!(\"{{}}{{}}\" , {target_str}, {val_str}).as_str())");
                }
                format!("{target_str} {aug_op} {val_str}")
            }
            StmtKind::If(if_stmt) => {
                let then_stmts: Vec<Stmt> = if_stmt.then_body.clone();
                let elif_branches: Vec<_> = if_stmt.elif_branches.clone();
                let else_body: Option<Vec<Stmt>> = if_stmt.else_body.clone();
                let then_block = self.gen_body(&then_stmts);
                // `x is T` condition: use `if let Ok(mut x) = x.try_cast::<T>()` to avoid
                // a use-after-move error when the body re-uses the variable as `(x as T)`.
                let head = if let ExprKind::BinOp(lhs, BinOp::Is, rhs) = &if_stmt.condition.kind {
                    let lhs_expr = self.gen_expr(lhs);
                    let type_name = match &rhs.kind {
                        ExprKind::Name(n) => n.clone(),
                        _ => self.gen_expr(rhs),
                    };
                    self.track_class_dep(&InferredType::Class(type_name.clone()));
                    format!("if let Ok(mut {lhs_expr}) = {lhs_expr}.try_cast::<{type_name}>()")
                } else {
                    let cond = self.gen_expr(&if_stmt.condition);
                    format!("if {cond}")
                };
                let mut out = format!("{head} {then_block}");
                for elif in &elif_branches {
                    let elif_cond = self.gen_expr(&elif.condition);
                    let elif_stmts: Vec<Stmt> = elif.body.clone();
                    let elif_block = self.gen_body(&elif_stmts);
                    out.push_str(&format!(" else if {elif_cond} {elif_block}"));
                }
                if let Some(else_stmts) = else_body {
                    let else_block = self.gen_body(&else_stmts);
                    out.push_str(&format!(" else {else_block}"));
                }
                out
            }
            StmtKind::For(for_stmt) => {
                let iter = self.gen_expr(&for_stmt.iterable);
                let var = for_stmt.variable.value.clone();
                self.local_names.insert(var.clone());
                let body_stmts: Vec<Stmt> = for_stmt.body.clone();
                let body_block = self.gen_body(&body_stmts);
                // gdext Array<T> and untyped Array do not implement IntoIterator
                // directly — iteration requires .iter_shared().
                // Exception: range() maps to a Rust integer range literal (0..n),
                // which already implements IntoIterator without .iter_shared().
                let is_range_call = matches!(
                    &for_stmt.iterable.kind,
                    ExprKind::Call { callee, .. }
                    if matches!(&callee.kind, ExprKind::Name(n) if n == "range")
                );
                let needs_iter_shared = !is_range_call && matches!(
                    for_stmt.iterable.inferred_type,
                    Some(InferredType::TypedArray(_)) | Some(InferredType::UntypedArray)
                );
                let iter = if needs_iter_shared {
                    format!("{iter}.iter_shared()")
                } else {
                    iter
                };
                format!("for {var} in {iter} {body_block}")
            }
            StmtKind::While(while_stmt) => {
                let cond = self.gen_expr(&while_stmt.condition);
                let body_stmts: Vec<Stmt> = while_stmt.body.clone();
                let body_block = self.gen_body(&body_stmts);
                format!("while {cond} {body_block}")
            }
            StmtKind::Match(match_stmt) => {
                let value_stmts = match_stmt.arms.iter().map(|arm| {
                    arm.body.iter()
                        .map(|s| self.gen_stmt(s))
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                }).collect::<Vec<_>>();
                let value = self.gen_expr(&match_stmt.value);
                let mut out = format!("match {value} {{");
                for (arm, body_stmts) in match_stmt.arms.iter().zip(value_stmts.iter()) {
                    let pat = self.gen_match_pattern(&arm.pattern);
                    let body = if body_stmts.is_empty() {
                        "{}".to_string()
                    } else {
                        format!("{{ {} }}", body_stmts.join("; "))
                    };
                    out.push_str(&format!(" {pat} => {body},"));
                }
                out.push_str(" }");
                out
            }
        }
    }

    // ── Helpers ────────────────────────────────────────────────────────────────

    /// Track a user-class type as a crate dependency if it's in the transpile set,
    /// or as a Godot class import otherwise.
    fn track_class_dep(&mut self, ty: &InferredType) {
        let name = match ty {
            InferredType::Class(n) => n,
            InferredType::Optional(inner) => match inner.as_ref() {
                InferredType::Class(n) => n,
                _ => return,
            },
            _ => return,
        };
        if self.transpile_names.contains(name.as_str()) {
            self.crate_deps.insert(name.clone());
        } else if self.api_map.is_godot_builtin_class(name) {
            self.track_godot_class_name(name);
        }
        // else: unknown user class not in current compilation — no import emitted
    }

    /// Track a Godot class name (as raw string) for `use godot::classes::Xxx;`.
    /// No-op if the name is empty, is a user transpile target, or is already
    /// re-exported by `godot::prelude::*`.
    fn track_godot_class_name(&mut self, name: &str) {
        // Classes, I-traits, and math/built-in types re-exported by `godot::prelude::*`.
        // These do NOT need `use godot::classes::Xxx;`.
        const PRELUDE_CLASSES: &[&str] = &[
            // Node types
            "Node", "Node2D", "Node3D", "Object", "RefCounted",
            "INode", "INode2D", "INode3D", "IObject", "IRefCounted",
            // Math/built-in types (in godot::prelude::* directly)
            "Vector2", "Vector2i", "Vector3", "Vector3i", "Vector4", "Vector4i",
            "Color", "Rect2", "Rect2i", "Transform2D", "Transform3D",
            "Basis", "Quaternion", "Plane", "Aabb", "Projection",
            "GString", "StringName", "NodePath", "Rid", "Callable", "Signal",
            "Dictionary", "Array", "VariantArray", "Variant",
            "PackedByteArray", "PackedFloat32Array", "PackedFloat64Array",
            "PackedInt32Array", "PackedInt64Array", "PackedStringArray",
            "PackedVector2Array", "PackedVector3Array", "PackedColorArray",
        ];
        if name.is_empty()
            || self.transpile_names.contains(name)
            || PRELUDE_CLASSES.contains(&name)
        {
            return;
        }
        self.godot_class_imports.insert(name.to_string());
    }

    /// Emit a sequence of statements as an inline block `{ s1; s2; ... }`.
    fn gen_body(&mut self, stmts: &[Stmt]) -> String {
        if stmts.is_empty() {
            return "{}".to_string();
        }
        let parts: Vec<String> = stmts
            .iter()
            .map(|s| self.gen_stmt(s))
            .filter(|s| !s.is_empty())
            .collect();
        if parts.is_empty() {
            "{}".to_string()
        } else {
            format!("{{ {}; }}", parts.join("; "))
        }
    }

    // ── Expression codegen ─────────────────────────────────────────────────────

    fn gen_expr(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::IntLit(n) => n.to_string(),
            ExprKind::FloatLit(f) => {
                if f.fract() == 0.0 && f.is_finite() {
                    format!("{f:.1}")
                } else {
                    f.to_string()
                }
            }
            ExprKind::StringLit(s) => {
                if s.contains('\n') {
                    let depth = {
                        let mut max = 0usize;
                        let mut run = 0usize;
                        for ch in s.chars() {
                            if ch == '#' { run += 1; max = max.max(run); } else { run = 0; }
                        }
                        max + 1
                    };
                    let hashes = "#".repeat(depth);
                    format!("r{hashes}\"{s}\"{hashes}")
                } else {
                    format!("\"{s}\"")
                }
            }
            ExprKind::StringNameLit(s) => format!("StringName::from(\"{s}\")"),
            ExprKind::NodePathLit(s) => format!("NodePath::from(\"{s}\")"),
            ExprKind::BoolLit(b) => b.to_string(),
            ExprKind::Null => "None".to_string(),
            ExprKind::Name(n) => {
                // GDScript global constants → Rust equivalents
                match n.as_str() {
                    "PI"  => return "std::f64::consts::PI".to_string(),
                    "TAU" => return "std::f64::consts::TAU".to_string(),
                    "INF" => return "f64::INFINITY".to_string(),
                    "NAN" => return "f64::NAN".to_string(),
                    _ => {}
                }
                // preload(path) consts: inline the load call at the use site since Rust
                // can't call functions in const context.
                if let Some(path) = self.preload_consts.get(n.as_str()) {
                    let path = path.clone();
                    self.track_godot_class_name("PackedScene");
                    return format!("godot::tools::load::<PackedScene>({path})");
                }
                // Bare class field references become `self.field`
                // unless shadowed by a local variable or parameter.
                if self.class_field_names.contains(n.as_str())
                    && !self.local_names.contains(n.as_str())
                {
                    if self.onready_gd_fields.contains(n.as_str()) {
                        format!("self.{n}.as_mut().unwrap()")
                    } else {
                        format!("self.{n}")
                    }
                } else if !self.local_names.contains(n.as_str())
                    && !self.class_field_names.contains(n.as_str())
                {
                    // Inherited base-class property read → self.base().getter()
                    if let Some(getter) = self.prop_getter(n.as_str()) {
                        return format!("self.base().{getter}");
                    }
                    n.clone()
                } else {
                    n.clone()
                }
            }
            ExprKind::SelfExpr => "self".to_string(),
            ExprKind::SuperExpr => "self.base()".to_string(),
            ExprKind::Attribute(obj, field) => {
                // Type-name receiver uses `::` (e.g. Vector3::ZERO)
                // For class enum constants (e.g. DisplayServer.WINDOW_MODE_FULLSCREEN),
                // the expression is typed as Enum { class, name } → use module path.
                if let ExprKind::Name(class_name) = &obj.kind {
                    // Use :: only for PascalCase type names (e.g. Vector3, DisplayServer).
                    // SCREAMING_SNAKE_CASE names (e.g. BULLET_SCENE) are constants — use . access.
                    let is_pascal_case = class_name.chars().next().map_or(false, |c| c.is_uppercase())
                        && class_name.chars().any(|c| c.is_lowercase());
                    if is_pascal_case {
                        // User-defined enum access (e.g. State.WALKING): no Godot import needed
                        if self.local_enum_names.contains(class_name.as_str())
                            || matches!(&expr.inferred_type, Some(InferredType::UserEnum { .. }))
                        {
                            let class_name = class_name.clone();
                            return format!("{class_name}::{}", field.value);
                        }
                        // Check if this attribute expression is a class enum constant
                        if let Some(InferredType::Enum { class: Some(_), name: enum_name }) = &expr.inferred_type {
                            // Import the snake_case module for the class
                            let snake_class = to_snake_case(class_name);
                            self.add_import(format!("use godot::classes::{snake_class};"));
                            let enum_name = enum_name.clone();
                            let variant = strip_enum_prefix(&enum_name, &field.value);
                            return format!("{snake_class}::{enum_name}::{variant}");
                        }
                        self.track_godot_class_name(class_name);
                        let class_name = class_name.clone();
                        return format!("{class_name}::{}", field.value);
                    }
                }
                // SceneTree property read: get_tree().paused → .is_paused()
                let obj_is_scene_tree = is_get_tree_call(obj)
                    || matches!(obj.inferred_type.as_ref(), Some(InferredType::Class(c)) if c == "SceneTree");
                if obj_is_scene_tree {
                    let obj_str = self.gen_expr(obj);
                    match field.value.as_str() {
                        "paused" => return format!("{obj_str}.is_paused()"),
                        "root"   => return format!("{obj_str}.get_root().unwrap()"),
                        _ => {}
                    }
                }
                // Gd<T> property access on known Godot classes: use getter method convention.
                // Skip user classes (in transpile_names) and math/primitive types (use InferredType variants).
                if let Some(InferredType::Class(class_name)) = &obj.inferred_type {
                    if !self.transpile_names.contains(class_name.as_str()) {
                        let obj_str = self.gen_expr(obj);
                        let getter = self.api_map
                            .resolve_property_getter(class_name, &field.value)
                            .unwrap_or_else(|| format!("get_{}()", field.value));
                        return format!("{obj_str}.{getter}");
                    }
                }
                let obj_str = self.gen_expr(obj);
                format!("{obj_str}.{}", field.value)
            }
            ExprKind::Subscript(obj, idx) => {
                let obj_str = self.gen_expr(obj);
                let idx_str = self.gen_expr(idx);
                format!("{obj_str}[{idx_str}]")
            }
            ExprKind::Call { callee, args, .. } => {
                // Generate arg expressions up-front
                let arg_exprs: Vec<String> = args.iter().map(|a| {
                    // StringNameLit: use raw string literal so &str satisfies AsArg<StringName>
                    if let ExprKind::StringNameLit(s) = &a.kind {
                        return format!("\"{}\"", s);
                    }
                    // StringLit: gen_expr returns "str" which is already &str — adding & would
                    // produce &&str, which breaks calls expecting impl AsArg<GString/StringName>.
                    if matches!(&a.kind, ExprKind::StringLit(_)) {
                        return self.gen_expr(a);
                    }
                    // String concatenation: produce format!(...).as_str() so the result is &str,
                    // which satisfies both AsArg<GString> and AsArg<StringName>.
                    // GString::from(String) is not implemented in gdext; &str avoids this issue.
                    if let ExprKind::BinOp(lhs_b, crate::ast::BinOp::Add, rhs_b) = &a.kind {
                        let is_str_concat =
                            matches!(lhs_b.inferred_type.as_ref(), Some(InferredType::GdString) | Some(InferredType::StringName))
                            || matches!(rhs_b.inferred_type.as_ref(), Some(InferredType::GdString) | Some(InferredType::StringName));
                        if is_str_concat {
                            let l = self.gen_expr(lhs_b);
                            let r = self.gen_expr(rhs_b);
                            return format!("format!(\"{{}}{{}}\" , {l}, {r}).as_str()");
                        }
                    }
                    // SelfExpr in argument position: Rust `self` is `&mut T` inside a #[func] method,
                    // but many API methods expect `impl AsArg<Gd<Object>>`. Use &self.to_gd(); the
                    // temporary lives long enough for the function call statement.
                    if matches!(&a.kind, ExprKind::SelfExpr) {
                        return "&self.to_gd()".to_string();
                    }
                    let s = self.gen_expr(a);
                    // NodePath, StringName and GString values must be passed by reference (AsArg is ByRef in gdext).
                    // Wrap in &(...) rather than &... to avoid operator-precedence bugs with compound expressions.
                    if matches!(a.inferred_type.as_ref(), Some(InferredType::NodePath) | Some(InferredType::StringName) | Some(InferredType::GdString)) {
                        format!("&({s})")
                    } else if matches!(a.inferred_type.as_ref(), Some(InferredType::Class(_)))
                        && s.contains("as_mut().unwrap()")
                    {
                        // &mut Gd<T> does not implement AsArg<Gd<Object>>; clone for owned Gd<T>.
                        // AsArg<Gd<Object>> is implemented for &Gd<T>, so borrow the clone.
                        format!("&{s}.clone()")
                    } else {
                        s
                    }
                }).collect();
                let arg_types: Vec<InferredType> = args
                    .iter()
                    .map(|a| a.inferred_type.clone().unwrap_or(InferredType::Variant))
                    .collect();

                match &callee.kind {
                    ExprKind::Name(name) => {
                        let name = name.clone();
                        // 0. get_node / get_node_or_null — use inferred type for the generic param.
                        if (name == "get_node" || name == "get_node_or_null") && !arg_exprs.is_empty() {
                            if let Some(InferredType::Class(c)) = expr.inferred_type.as_ref() {
                                if c != "Node" {
                                    self.track_godot_class_name(c);
                                    let class_name = c.clone();
                                    return format!("self.base().get_node_as::<{class_name}>({})", arg_exprs[0]);
                                }
                            }
                        }
                        // 1. Try free call
                        if let Some(mapped) =
                            self.api_map.map_free_call(&name, &arg_types)
                        {
                            let imports = mapped.required_imports.clone();
                            for imp in imports {
                                self.add_import(imp);
                            }
                            return substitute_args(&mapped.expression, &arg_exprs);
                        }
                        // 2. Try implicit self-method call
                        if let Some(self_type) = self.self_class.clone() {
                            if let Some(mapped) = self
                                .api_map
                                .map_method_call(&self_type, &name, &arg_types)
                            {
                                let imports = mapped.required_imports.clone();
                                for imp in imports {
                                    self.add_import(imp);
                                }
                                return substitute_args(&mapped.expression, &arg_exprs);
                            }
                        }
                        // 3. Own-class method call — bare name → self.method(args)
                        if self.class_method_names.contains(&name)
                            && !self.local_names.contains(&name)
                        {
                            return format!("self.{name}({})", arg_exprs.join(", "));
                        }
                        // 4. Emit verbatim
                        format!("{name}({})", arg_exprs.join(", "))
                    }
                    ExprKind::Attribute(receiver, method) => {
                        // super.method(args) → self.base_mut().method(args)
                        if let ExprKind::SuperExpr = &receiver.kind {
                            let method_name = method.value.trim_start_matches('_').to_string();
                            return format!("self.base_mut().{}({})", method_name, arg_exprs.join(", "));
                        }

                        // signal.emit(args...) → self.emit_signal("name", &[...])
                        if method.value == "emit" {
                            if let ExprKind::Name(sig_name) = &receiver.kind {
                                if self.signal_names.contains(sig_name.as_str()) {
                                    let sig_name = sig_name.clone();
                                    let variant_args: Vec<String> = arg_exprs.iter()
                                        .map(|a| format!("{a}.to_variant()"))
                                        .collect();
                                    return format!(
                                        "self.base_mut().emit_signal(&StringName::from(\"{sig_name}\"), &[{}])",
                                        variant_args.join(", ")
                                    );
                                }
                            }
                            // obj.signal_name.emit(args) → obj.emit_signal("signal_name", &[...])
                            // Used when emitting a signal defined on another object.
                            if let ExprKind::Attribute(obj_expr, sig_field) = &receiver.kind {
                                let obj_str = self.gen_expr(obj_expr);
                                let sig_name = sig_field.value.clone();
                                let variant_args: Vec<String> = arg_exprs.iter()
                                    .map(|a| format!("{a}.to_variant()"))
                                    .collect();
                                return format!(
                                    "{obj_str}.emit_signal(&StringName::from(\"{sig_name}\"), &[{}])",
                                    variant_args.join(", ")
                                );
                            }
                        }

                        // Type-name receiver (PascalCase only) — try api_map first, then use `::` separator.
                        // SCREAMING_SNAKE_CASE names are constants, not types — fall through to normal method call.
                        if let ExprKind::Name(rn) = &receiver.kind {
                            let is_pascal_case_recv = rn.chars().next().map_or(false, |c| c.is_uppercase())
                                && rn.chars().any(|c| c.is_lowercase());
                            if is_pascal_case_recv {
                                self.track_godot_class_name(rn);
                                let rn = rn.clone();
                                let method_name = method.value.clone();
                                let receiver_type = receiver
                                    .inferred_type
                                    .clone()
                                    .unwrap_or(InferredType::Variant);
                                if let Some(mapped) = self.api_map.map_method_call(
                                    &receiver_type,
                                    &method_name,
                                    &arg_types,
                                ) {
                                    let imports = mapped.required_imports.clone();
                                    for imp in imports {
                                        self.add_import(imp);
                                    }
                                    return substitute_args_with_self(&mapped.expression, &rn, &arg_exprs);
                                }
                                return format!("{rn}::{method_name}({})", arg_exprs.join(", "));
                            }
                        }

                        let raw_receiver_str = self.gen_expr(receiver);
                        let method_name = method.value.clone();
                        let receiver_type = receiver
                            .inferred_type
                            .clone()
                            .unwrap_or(InferredType::Variant);
                        // Optional receivers: unwrap before calling (e.g. get_root().method()).
                        // Use .clone().unwrap() for Optional(Class(_)) to avoid "cannot move
                        // out of struct field" errors when the receiver is a named field.
                        let receiver_str = match &receiver_type {
                            InferredType::Optional(inner)
                                if matches!(inner.as_ref(), InferredType::Class(_)) =>
                            {
                                format!("{raw_receiver_str}.clone().unwrap()")
                            }
                            InferredType::Optional(_) => {
                                format!("{raw_receiver_str}.unwrap()")
                            }
                            _ => raw_receiver_str,
                        };
                        // When unwrapped, use the inner type for api_map lookup
                        let effective_receiver_type = match &receiver_type {
                            InferredType::Optional(inner) => *inner.clone(),
                            other => other.clone(),
                        };

                        if let Some(mapped) = self.api_map.map_method_call(
                            &effective_receiver_type,
                            &method_name,
                            &arg_types,
                        ) {
                            // Skip expressions that hard-code `self.base…` — those are
                            // designed for bare (implicit-self) calls and would silently
                            // discard the explicit receiver.
                            let uses_literal_self_base = mapped.expression.contains("self.base")
                                && !mapped.expression.contains("{self}");
                            if !uses_literal_self_base {
                                let imports = mapped.required_imports.clone();
                                for imp in imports {
                                    self.add_import(imp);
                                }
                                return substitute_args_with_self(&mapped.expression, &receiver_str, &arg_exprs);
                            }
                        }
                        // StringName args must be passed by ref at call sites not covered by the api_map
                        let final_args: Vec<String> = arg_exprs.iter().zip(arg_types.iter())
                            .map(|(e, t)| if matches!(t, InferredType::StringName) { format!("&{e}") } else { e.clone() })
                            .collect();
                        // User-class methods (user-defined #[func]) are not on Gd<T> directly —
                        // must call .bind_mut() first to get &mut T, then dispatch the method.
                        // Only apply bind_mut when the method is known to be user-defined
                        // (tracked as "ClassName::method_name" in transpile_names). Inherited
                        // Godot API methods (queue_free, set_as_top_level, etc.) must be called
                        // directly on Gd<T> without bind_mut.
                        if let InferredType::Class(class) = &effective_receiver_type {
                            if self.transpile_names.contains(class.as_str()) {
                                let is_user_method = self.transpile_names
                                    .contains(&format!("{class}::{method_name}"));
                                if is_user_method {
                                    // User-defined GDScript `float` params are f64 in Rust.
                                    // Vector/color components (.x, .y, .z, .w, .r, .g, .b, .a)
                                    // are f32 in gdext, so cast them to f64 at the call site.
                                    let coerced: Vec<String> = final_args.iter().zip(arg_types.iter())
                                        .map(|(e, t)| {
                                            if matches!(t, InferredType::Float) {
                                                let is_comp = e.ends_with(".x") || e.ends_with(".y")
                                                    || e.ends_with(".z") || e.ends_with(".w")
                                                    || e.ends_with(".r") || e.ends_with(".g")
                                                    || e.ends_with(".b") || e.ends_with(".a");
                                                if is_comp { return format!("({e}) as f64"); }
                                            }
                                            e.clone()
                                        })
                                        .collect();
                                    return format!("{receiver_str}.bind_mut().{method_name}({})", coerced.join(", "));
                                }
                                // else: inherited Godot method — fall through to direct call below
                            }
                        }
                        format!("{receiver_str}.{method_name}({})", final_args.join(", "))
                    }
                    _ => {
                        let callee_str = self.gen_expr(callee);
                        format!("{callee_str}({})", arg_exprs.join(", "))
                    }
                }
            }
            ExprKind::BinOp(lhs, op, rhs) => {
                let lhs_type = lhs.inferred_type.clone().unwrap_or(InferredType::Variant);
                let rhs_type = rhs.inferred_type.clone().unwrap_or(InferredType::Variant);
                // String format operator: `"fmt %s" % val` → `format!("fmt {}", val)`
                if matches!(op, BinOp::Mod) && lhs_type == InferredType::GdString {
                    let fmt_str = if let ExprKind::StringLit(s) = &lhs.kind {
                        convert_gdscript_format_string(s)
                    } else {
                        self.gen_expr(lhs)
                    };
                    let args = if let ExprKind::Array(elems) = &rhs.kind {
                        elems.iter().map(|e| self.gen_expr(e)).collect::<Vec<_>>().join(", ")
                    } else {
                        self.gen_expr(rhs)
                    };
                    return if args.is_empty() {
                        format!("format!({fmt_str})")
                    } else {
                        format!("format!({fmt_str}, {args})")
                    };
                }
                let l = self.gen_expr(lhs);
                let r = self.gen_expr(rhs);
                // Coerce Float/Int mixed arithmetic: both sides cast to f64 to avoid
                // Rust's strict type rules (f32*i64, i64*f64, f64/{integer} etc.).
                // Also coerce Float * Variant when the Variant is actually a float at runtime
                // (e.g. vector component read through an unresolved method chain).
                let (l, r) = match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                        let l_float = matches!(lhs_type, InferredType::Float);
                        let r_float = matches!(rhs_type, InferredType::Float);
                        let l_int   = matches!(lhs_type, InferredType::Int);
                        let r_int   = matches!(rhs_type, InferredType::Int);
                        let l_var   = matches!(lhs_type, InferredType::Variant);
                        let r_var   = matches!(rhs_type, InferredType::Variant);
                        let l_vec = matches!(lhs_type,
                            InferredType::Vector2 | InferredType::Vector3 | InferredType::Vector4 |
                            InferredType::Vector2i | InferredType::Vector3i | InferredType::Vector4i);
                        let r_vec = matches!(rhs_type,
                            InferredType::Vector2 | InferredType::Vector3 | InferredType::Vector4 |
                            InferredType::Vector2i | InferredType::Vector3i | InferredType::Vector4i);
                        if (l_float && r_int) || (l_int && r_float) {
                            (format!("({l}) as f64"), format!("({r}) as f64"))
                        } else if l_float && r_var {
                            // Float op Variant: normalize both to f64 (Variant is likely f32)
                            (format!("({l}) as f64"), format!("({r}) as f64"))
                        } else if l_var && r_float {
                            (format!("({l}) as f64"), format!("({r}) as f64"))
                        } else if l_vec && r_float {
                            // Vector * f64 → cast f64 to f32 (gdext vectors use f32 scalar)
                            (l, format!("({r}) as f32"))
                        } else if l_float && r_vec {
                            (format!("({l}) as f32"), r)
                        } else if l_float && r_float {
                            // Both Float: one may be a Vector2/3 component (f32 in Rust) while the
                            // other is a true f64 scalar.  Detect component access by field suffix.
                            let l_comp = l.ends_with(".x") || l.ends_with(".y") || l.ends_with(".z")
                                || l.ends_with(".w") || l.ends_with(".r") || l.ends_with(".g")
                                || l.ends_with(".b") || l.ends_with(".a");
                            let r_comp = r.ends_with(".x") || r.ends_with(".y") || r.ends_with(".z")
                                || r.ends_with(".w") || r.ends_with(".r") || r.ends_with(".g")
                                || r.ends_with(".b") || r.ends_with(".a");
                            if l_comp || r_comp {
                                let ll = if l_comp { format!("({l}) as f64") } else { l };
                                let rr = if r_comp { format!("({r}) as f64") } else { r };
                                (ll, rr)
                            } else {
                                (l, r)
                            }
                        } else {
                            (l, r)
                        }
                    }
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
                        // Comparing Float to Int literal: coerce int literal to float
                        let l_float = matches!(lhs_type, InferredType::Float);
                        let r_float = matches!(rhs_type, InferredType::Float);
                        let l_int   = matches!(lhs_type, InferredType::Int);
                        let r_int   = matches!(rhs_type, InferredType::Int);
                        let r_is_int_literal = r_int && matches!(rhs.kind, ExprKind::IntLit(_));
                        let l_is_int_literal = l_int && matches!(lhs.kind, ExprKind::IntLit(_));
                        if l_float && r_is_int_literal {
                            (l, format!("{r}.0"))
                        } else if r_float && l_is_int_literal {
                            (format!("{l}.0"), r)
                        } else {
                            (l, r)
                        }
                    }
                    _ => (l, r),
                };
                match op {
                    BinOp::Add => {
                        // GString concatenation: `&str + GString` is not defined in Rust.
                        // Use format! + GString::from(&str) since GString: From<&str> but not From<String>.
                        let l_gdstr = matches!(lhs_type, InferredType::GdString);
                        let r_gdstr = matches!(rhs_type, InferredType::GdString);
                        if l_gdstr || r_gdstr {
                            format!("GString::from(format!(\"{{}}{{}}\" , {l}, {r}).as_str())")
                        } else {
                            format!("{l} + {r}")
                        }
                    }
                    BinOp::Sub => format!("{l} - {r}"),
                    BinOp::Mul => format!("{l} * {r}"),
                    BinOp::Div => format!("{l} / {r}"),
                    BinOp::Mod => format!("{l} % {r}"),
                    BinOp::Eq | BinOp::Ne => {
                        let op_str = if matches!(op, BinOp::Eq) { "==" } else { "!=" };
                        // GdString and StringName are incomparable directly in Rust.
                        // Convert StringName to GString to allow comparison.
                        let l_gdstr = matches!(lhs_type, InferredType::GdString);
                        let r_strname = matches!(rhs_type, InferredType::StringName);
                        let l_strname = matches!(lhs_type, InferredType::StringName);
                        let r_gdstr = matches!(rhs_type, InferredType::GdString);
                        // GString::from takes &StringName (not owned); wrap in &() to avoid
                        // the From<StringName> impl which doesn't exist in gdext.
                        if l_gdstr && r_strname {
                            format!("{l} {op_str} GString::from(&({r}))")
                        } else if l_strname && r_gdstr {
                            format!("GString::from(&({l})) {op_str} {r}")
                        } else {
                            format!("{l} {op_str} {r}")
                        }
                    }
                    BinOp::Lt => format!("{l} < {r}"),
                    BinOp::Gt => format!("{l} > {r}"),
                    BinOp::Le => format!("{l} <= {r}"),
                    BinOp::Ge => format!("{l} >= {r}"),
                    BinOp::And => format!("{l} && {r}"),
                    BinOp::Or => format!("{l} || {r}"),
                    BinOp::BitAnd => format!("{l} & {r}"),
                    BinOp::BitOr => format!("{l} | {r}"),
                    BinOp::BitXor => format!("{l} ^ {r}"),
                    BinOp::Shl => format!("{l} << {r}"),
                    BinOp::Shr => format!("{l} >> {r}"),
                    BinOp::Pow => {
                        match (&lhs_type, &rhs_type) {
                            (InferredType::Int, InferredType::Int) =>
                                format!("{l}.pow({r} as u32)"),
                            (InferredType::Float, _) =>
                                format!("{l}.powf({r} as f64)"),
                            (_, InferredType::Float) =>
                                format!("({l} as f64).powf({r})"),
                            _ =>
                                format!("{l}.powf({r} as f64)"),
                        }
                    }
                    BinOp::Is => {
                        // rhs is a type name expression
                        let type_name = match &rhs.kind {
                            ExprKind::Name(n) => n.clone(),
                            _ => r.clone(),
                        };
                        // Track the type so the correct import is emitted
                        self.track_class_dep(&InferredType::Class(type_name.clone()));
                        format!("{l}.try_cast::<{type_name}>().is_ok()")
                    }
                    BinOp::IsNot => {
                        let type_name = match &rhs.kind {
                            ExprKind::Name(n) => n.clone(),
                            _ => r.clone(),
                        };
                        // Track the type so the correct import is emitted
                        self.track_class_dep(&InferredType::Class(type_name.clone()));
                        format!("!{l}.try_cast::<{type_name}>().is_ok()")
                    }
                    BinOp::In => {
                        // x in arr → arr.contains(x)
                        format!("{r}.contains({l})")
                    }
                    BinOp::NotIn => {
                        format!("!{r}.contains({l})")
                    }
                    BinOp::As => {
                        // Type cast
                        match &rhs.kind {
                            ExprKind::Name(type_name) => {
                                match type_name.as_str() {
                                    "int" | "int64" => format!("{l} as i64"),
                                    "float" | "float64" => format!("{l} as f64"),
                                    _ => {
                                        // Track the cast target type for import generation
                                        self.track_class_dep(&InferredType::Class(type_name.clone()));
                                        // In gdext, PackedScene::instantiate() returns Option<Gd<Node>>;
                                        // must .unwrap() before .cast::<T>().
                                        let l = if l.ends_with(".instantiate()") {
                                            format!("{l}.unwrap()")
                                        } else {
                                            l
                                        };
                                        format!("{l}.cast::<{type_name}>()")
                                    }
                                }
                            }
                            _ => format!("{l} as {r}")
                        }
                    }
                }
            }
            ExprKind::UnaryOp(op, e) => {
                let inner = self.gen_expr(e);
                match op {
                    UnaryOp::Neg => format!("-{inner}"),
                    UnaryOp::Not | UnaryOp::BitNot => format!("!({inner})"),
                }
            }
            ExprKind::Await(e) => {
                // await callable.call() falls through to the general co_await! path
                // P3: own-signal await — emit self.base().to_gd().signal_name()
                if let ExprKind::Name(n) = &e.kind {
                    let n = n.clone();
                    if self.signal_names.contains(&n) {
                        self.add_import("use gdext_coroutines::prelude::*;".to_string());
                        self.external_crate_deps.insert(("gdext_coroutines".to_string(), "0.2".to_string()));
                        return format!("co_await!(self.base().to_gd().{n}())");
                    }
                }
                // General case: co_await!(expr)
                let inner = self.gen_expr(e);
                self.add_import("use gdext_coroutines::prelude::*;".to_string());
                self.external_crate_deps.insert(("gdext_coroutines".to_string(), "0.2".to_string()));
                format!("co_await!({inner})")
            }
            ExprKind::Ternary { condition, then_expr, else_expr } => {
                let cond = self.gen_expr(condition);
                let then = self.gen_expr(then_expr);
                let els = self.gen_expr(else_expr);
                format!("if {cond} {{ {then} }} else {{ {els} }}")
            }
            ExprKind::Lambda { params, body, .. } => {
                let param_list: Vec<String> = params.iter().enumerate().map(|(i, p)| {
                    let name = if p.name.value.is_empty() {
                        format!("_arg_{i}")
                    } else {
                        p.name.value.clone()
                    };
                    format!("{name}: Variant")
                }).collect();
                let body_stmts: Vec<String> = body.iter()
                    .map(|s| self.gen_stmt(s))
                    .filter(|s| !s.is_empty())
                    .map(|s| format!("        {s};"))
                    .collect();
                let body_str = body_stmts.join("\n");
                format!("Callable::from_fn(|{}| {{\n{}\n    }})", param_list.join(", "), body_str)
            }
            ExprKind::Array(items) => {
                let items: Vec<_> = items.iter().map(|e| self.gen_expr(e)).collect();
                format!("vec![{}]", items.join(", "))
            }
            ExprKind::Dict(pairs) => {
                if pairs.is_empty() {
                    return "Dictionary::new()".to_string();
                }
                let pairs: Vec<(Expr, Expr)> = pairs.clone();
                let mut out = String::from("{ let mut _d = Dictionary::new();");
                for (k, v) in &pairs {
                    let key = self.gen_expr(k);
                    let val = self.gen_expr(v);
                    out.push_str(&format!(" _d.set({key}.into(), {val}.to_variant());"));
                }
                out.push_str(" _d }");
                out
            }
            ExprKind::Slice { object, start, stop } => {
                let obj_str = self.gen_expr(object);
                let range = match (start, stop) {
                    (None, None) => "..".to_string(),
                    (Some(a), None) => format!("{}..", self.gen_expr(a)),
                    (None, Some(b)) => format!("..{}", self.gen_expr(b)),
                    (Some(a), Some(b)) => format!("{}..{}", self.gen_expr(a), self.gen_expr(b)),
                };
                format!("{obj_str}[{range}]")
            }
            ExprKind::GetNode(path) => {
                // Use the inferred type for the generic parameter when more specific than Node.
                let class_name = match expr.inferred_type.as_ref() {
                    Some(InferredType::Class(c)) if c != "Node" => {
                        self.track_godot_class_name(c);
                        c.clone()
                    }
                    _ => "Node".to_string(),
                };
                let path_arg = format!("\"{}\"", path.value);
                if class_name == "Node" {
                    let self_type = InferredType::Class("Node".to_string());
                    if let Some(mapped) =
                        self.api_map.map_method_call(&self_type, "get_node", &[])
                    {
                        let imports = mapped.required_imports.clone();
                        for imp in imports {
                            self.add_import(imp);
                        }
                        substitute_args(&mapped.expression, &[path_arg])
                    } else {
                        format!("self.base().get_node_as::<Node>({path_arg})")
                    }
                } else {
                    format!("self.base().get_node_as::<{class_name}>({path_arg})")
                }
            }
            ExprKind::UniqueNode(path) => {
                let class_name = match expr.inferred_type.as_ref() {
                    Some(InferredType::Class(c)) if c != "Node" => {
                        self.track_godot_class_name(c);
                        c.clone()
                    }
                    _ => "Node".to_string(),
                };
                format!("self.base().get_node_as::<{class_name}>(\"%{}\")", path.value)
            }
        }
    }

    // ── Helpers ────────────────────────────────────────────────────────────────

    /// Map a GDScript type name string to its Rust equivalent via the TypeMap.
    fn map_type_name(&self, name: &str) -> String {
        let inferred = match name {
            "int" => InferredType::Int,
            "float" => InferredType::Float,
            "bool" => InferredType::Bool,
            "String" => InferredType::GdString,
            "StringName" => InferredType::StringName,
            "NodePath" => InferredType::NodePath,
            "Vector2" => InferredType::Vector2,
            "Vector2i" => InferredType::Vector2i,
            "Vector3" => InferredType::Vector3,
            "Vector3i" => InferredType::Vector3i,
            "Vector4" => InferredType::Vector4,
            "Color" => InferredType::Color,
            "Rect2" => InferredType::Rect2,
            "Rect2i" => InferredType::Rect2i,
            "Dictionary" => InferredType::Dictionary,
            "Variant" => InferredType::Variant,
            "void" => InferredType::Void,
            other => InferredType::Class(other.to_string()),
        };
        let s = self.type_map.map_type(&inferred);
        if s.is_empty() { "Variant".to_string() } else { s }
    }

    fn gen_match_pattern(&mut self, pattern: &MatchPattern) -> String {
        match pattern {
            MatchPattern::Wildcard => "_".to_string(),
            MatchPattern::Literal(expr) => {
                match &expr.kind {
                    ExprKind::IntLit(n) => n.to_string(),
                    ExprKind::FloatLit(f) => f.to_string(),
                    ExprKind::StringLit(s) => format!("\"{s}\""),
                    ExprKind::BoolLit(b) => b.to_string(),
                    ExprKind::UnaryOp(UnaryOp::Neg, inner) => {
                        match &inner.kind {
                            ExprKind::IntLit(n) => format!("-{n}"),
                            ExprKind::FloatLit(f) => format!("-{f}"),
                            _ => {
                                self.errors.push(CodegenError::UnsupportedConstruct {
                                    description: "complex literal match pattern not yet supported, emitting wildcard".to_string(),
                                    span: expr.span.clone(),
                                });
                                "_".to_string()
                            }
                        }
                    }
                    _ => {
                        self.errors.push(CodegenError::UnsupportedConstruct {
                            description: "complex literal match pattern not yet supported, emitting wildcard".to_string(),
                            span: expr.span.clone(),
                        });
                        "_".to_string()
                    }
                }
            }
            MatchPattern::Binding { name, .. } => name.value.clone(),
            MatchPattern::EnumVariant { enum_name, variant } => {
                format!("{}::{}", enum_name.value, variant.value)
            }
            MatchPattern::Alternative(patterns) => {
                let parts: Vec<String> = patterns.iter().map(|p| self.gen_match_pattern(p)).collect();
                parts.join(" | ")
            }
            MatchPattern::Array(patterns) => {
                let parts: Vec<String> = patterns.iter().map(|p| self.gen_match_pattern(p)).collect();
                format!("[{}]", parts.join(", "))
            }
            MatchPattern::Rest => "..".to_string(),
        }
    }

    fn gen_static_var(&mut self, sv: &ClassVar) -> String {
        let static_name = sv.name.value.to_ascii_uppercase().replace('-', "_");
        let ty = sv.inferred_type.as_ref().cloned().or_else(|| {
            sv.type_hint.as_ref().map(|th| match th.name() {
                "int" => InferredType::Int,
                "bool" => InferredType::Bool,
                "float" => InferredType::Float,
                _ => InferredType::Float,
            })
        }).unwrap_or(InferredType::Float);

        match ty {
            InferredType::Int => {
                let val = sv.default_value.as_ref().map(|e| self.gen_expr(e)).unwrap_or_else(|| "0".to_string());
                self.add_import("use std::sync::atomic::{AtomicI64, Ordering};".to_string());
                format!("static {static_name}: AtomicI64 = AtomicI64::new({val});\n")
            }
            InferredType::Bool => {
                let val = sv.default_value.as_ref().map(|e| self.gen_expr(e)).unwrap_or_else(|| "false".to_string());
                self.add_import("use std::sync::atomic::{AtomicBool, Ordering};".to_string());
                format!("static {static_name}: AtomicBool = AtomicBool::new({val});\n")
            }
            _ => {
                let val = sv.default_value.as_ref().map(|e| self.gen_expr(e)).unwrap_or_else(|| "0.0".to_string());
                self.add_import("use std::sync::Mutex;".to_string());
                format!("static {static_name}: Mutex<f64> = Mutex::new({val});\n")
            }
        }
    }

    fn gen_inner_class(&mut self, ic: &InnerClass) -> String {
        let base = ic.extends.as_ref().map(|s| s.value.as_str()).unwrap_or("RefCounted");
        let name = &ic.name.value;
        let mut out = String::from("\n");

        // ── Struct definition ──────────────────────────────────────────────────
        out.push_str(&format!("#[derive(GodotClass)]\n#[class(base = {base})]\npub struct {name} {{\n    #[base]\n    base: Base<{base}>,\n"));
        for item in &ic.items {
            if let Item::ClassVar(cv) = item {
                let rust_type = match &cv.inferred_type {
                    Some(t) => self.type_map.map_type(t),
                    None => match &cv.type_hint {
                        Some(th) => self.map_type_name(th.name()),
                        None => "Variant".to_string(),
                    },
                };
                out.push_str(&format!("    pub {}: {rust_type},\n", cv.name.value));
            }
        }
        out.push_str("}\n");

        // ── Classify methods ───────────────────────────────────────────────────
        let mut virtual_methods: Vec<&Func> = Vec::new();
        let mut public_methods: Vec<&Func> = Vec::new();
        let mut private_methods: Vec<&Func> = Vec::new();
        for item in &ic.items {
            if let Item::Func(f) = item {
                if f.is_virtual {
                    virtual_methods.push(f);
                } else if f.name.value.starts_with('_') {
                    private_methods.push(f);
                } else {
                    public_methods.push(f);
                }
            }
        }

        // ── Virtual trait impl ─────────────────────────────────────────────────
        if !virtual_methods.is_empty() {
            let default_trait = format!("I{base}");
            let trait_name = virtual_methods
                .first()
                .and_then(|f| f.virtual_trait.as_deref())
                .unwrap_or(&default_trait)
                .to_string();
            out.push_str(&format!("\n#[godot_api]\nimpl {trait_name} for {name} {{\n"));
            let method_strs: Vec<String> = virtual_methods.iter()
                .map(|f| self.gen_virtual_method(f))
                .collect();
            for s in method_strs {
                out.push_str(&s);
            }
            out.push_str("}\n");
        }

        // ── Godot API impl (public methods) ────────────────────────────────────
        if !public_methods.is_empty() {
            out.push_str(&format!("\n#[godot_api]\nimpl {name} {{\n"));
            let pub_strs: Vec<String> = public_methods.iter()
                .map(|f| self.gen_public_method(f))
                .collect();
            for s in pub_strs {
                out.push_str(&s);
            }
            out.push_str("}\n");
        }

        // ── Plain impl (private non-virtual methods) ───────────────────────────
        if !private_methods.is_empty() {
            out.push_str(&format!("\nimpl {name} {{\n"));
            let priv_strs: Vec<String> = private_methods.iter()
                .map(|f| self.gen_private_method(f))
                .collect();
            for s in priv_strs {
                out.push_str(&s);
            }
            out.push_str("}\n");
        }

        out
    }
}

// ── Utilities ─────────────────────────────────────────────────────────────────

fn is_onready(f: &ClassVar) -> bool {
    f.annotations.iter().any(|a| matches!(a, Annotation::OnReady))
}

/// Returns true if any statement in `body` (recursively) contains a direct
/// call to a function named `fn_name`. Used to detect recursive coroutines.
fn body_contains_call_to(body: &[Stmt], fn_name: &str) -> bool {
    body.iter().any(|s| stmt_contains_call_to(s, fn_name))
}

fn stmt_contains_call_to(stmt: &Stmt, fn_name: &str) -> bool {
    match &stmt.kind {
        StmtKind::ExprStmt(e) => expr_contains_call_to(e, fn_name),
        StmtKind::Return(Some(e)) => expr_contains_call_to(e, fn_name),
        StmtKind::Return(None) => false,
        StmtKind::Pass | StmtKind::Break | StmtKind::Continue | StmtKind::Breakpoint => false,
        StmtKind::Assert { condition, message } => {
            expr_contains_call_to(condition, fn_name)
                || message.as_ref().map_or(false, |m| expr_contains_call_to(m, fn_name))
        }
        StmtKind::VarDecl(vd) => vd.initializer.as_ref().map_or(false, |e| expr_contains_call_to(e, fn_name)),
        StmtKind::Assign(a) => expr_contains_call_to(&a.value, fn_name),
        StmtKind::AugAssign(a) => expr_contains_call_to(&a.value, fn_name),
        StmtKind::If(if_stmt) => {
            body_contains_call_to(&if_stmt.then_body, fn_name)
                || if_stmt.elif_branches.iter().any(|b| body_contains_call_to(&b.body, fn_name))
                || if_stmt.else_body.as_ref().map_or(false, |b| body_contains_call_to(b, fn_name))
        }
        StmtKind::For(for_stmt) => body_contains_call_to(&for_stmt.body, fn_name),
        StmtKind::While(while_stmt) => body_contains_call_to(&while_stmt.body, fn_name),
        StmtKind::Match(match_stmt) => match_stmt.arms.iter().any(|arm| body_contains_call_to(&arm.body, fn_name)),
        StmtKind::ChainedAssign { targets, value } => {
            targets.iter().any(|t| expr_contains_call_to(t, fn_name))
                || expr_contains_call_to(value, fn_name)
        }
    }
}

fn expr_contains_call_to(expr: &Expr, fn_name: &str) -> bool {
    match &expr.kind {
        ExprKind::Call { callee, args, .. } => {
            if let ExprKind::Name(n) = &callee.kind {
                if n == fn_name { return true; }
            }
            args.iter().any(|a| expr_contains_call_to(a, fn_name))
        }
        ExprKind::Attribute(obj, _) => expr_contains_call_to(obj, fn_name),
        ExprKind::Subscript(obj, idx) => expr_contains_call_to(obj, fn_name) || expr_contains_call_to(idx, fn_name),
        ExprKind::Await(e) => expr_contains_call_to(e, fn_name),
        ExprKind::BinOp(l, _, r) => expr_contains_call_to(l, fn_name) || expr_contains_call_to(r, fn_name),
        ExprKind::UnaryOp(_, e) => expr_contains_call_to(e, fn_name),
        ExprKind::Ternary { condition, then_expr, else_expr } => {
            expr_contains_call_to(condition, fn_name)
                || expr_contains_call_to(then_expr, fn_name)
                || expr_contains_call_to(else_expr, fn_name)
        }
        ExprKind::Array(items) => items.iter().any(|e| expr_contains_call_to(e, fn_name)),
        _ => false,
    }
}

/// Replace `{self}`, `{0}`, `{1}`, … placeholders in `template`.
/// Convert a GDScript format string to a Rust format string.
/// Replaces `%s`, `%d`, `%f`, `%v` with `{}` and wraps in quotes.
fn convert_gdscript_format_string(s: &str) -> String {
    let converted = s
        .replace("%s", "{}")
        .replace("%d", "{}")
        .replace("%f", "{}")
        .replace("%v", "{}");
    format!("\"{converted}\"")
}

/// `{self}` is replaced by `self_expr` if provided.
/// `{0}`, `{1}`, etc. are replaced by the corresponding element of `args`.
fn substitute_args(template: &str, args: &[String]) -> String {
    let mut result = template.to_string();
    for (i, arg) in args.iter().enumerate() {
        result = result.replace(&format!("{{{i}}}"), arg);
    }
    result
}

fn substitute_args_with_self(template: &str, self_expr: &str, args: &[String]) -> String {
    let mut result = template.replace("{self}", self_expr);
    for (i, arg) in args.iter().enumerate() {
        result = result.replace(&format!("{{{i}}}"), arg);
    }
    result
}


/// Returns true when `expr` is a zero-argument call to `get_tree`.
fn is_get_tree_call(expr: &Expr) -> bool {
    if let ExprKind::Call { callee, args, .. } = &expr.kind {
        if args.is_empty() {
            if let ExprKind::Name(n) = &callee.kind {
                return n == "get_tree";
            }
        }
    }
    false
}
