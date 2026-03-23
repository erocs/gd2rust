//! Code Generator — traverses a fully-annotated `ast::File` and emits target-language
//! source text.
//!
//! See `docs/api/codegen.md` for the full API specification.

use std::collections::HashSet;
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
) -> (GeneratedSource, Vec<CodegenError>) {
    let mut gen = Generator::new(type_map, api_map, transpile_names, file);
    let src = gen.run(file);
    (src, gen.errors)
}

// ── Generator ─────────────────────────────────────────────────────────────────

struct Generator<'a> {
    type_map: &'a dyn TypeMap,
    api_map: &'a dyn ApiMap,
    transpile_names: &'a HashSet<String>,
    /// Inferred type of `self` — i.e. `Class(extends_name)` — used to route
    /// implicit self-method calls (e.g. bare `get_node(...)` inside a Node class).
    self_class: Option<InferredType>,
    imports: Vec<String>,
    crate_deps: HashSet<String>,
    /// External (registry) crate deps collected during codegen, e.g. gdext_coroutines.
    external_crate_deps: HashSet<(String, String)>,
    /// Signal names declared in the current file — used to detect own-signal awaits.
    signal_names: HashSet<String>,
    pub errors: Vec<CodegenError>,
}

impl<'a> Generator<'a> {
    fn new(
        type_map: &'a dyn TypeMap,
        api_map: &'a dyn ApiMap,
        transpile_names: &'a HashSet<String>,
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
        Generator {
            type_map,
            api_map,
            transpile_names,
            self_class,
            imports: Vec::new(),
            crate_deps: HashSet::new(),
            external_crate_deps: HashSet::new(),
            signal_names,
            errors: Vec::new(),
        }
    }

    fn add_import(&mut self, import: String) {
        if !self.imports.contains(&import) {
            self.imports.push(import);
        }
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
        let base = file
            .extends
            .as_ref()
            .map(|s| s.value.as_str())
            .unwrap_or("RefCounted");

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
                    let mut s = format!("\nenum {} {{\n", e.name.value);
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
                    let val = self.gen_expr(&c.value);
                    let rust_type = match &c.inferred_type {
                        Some(t) => {
                            let s = self.type_map.map_type(t);
                            if s.is_empty() { "Variant".to_string() } else { s }
                        }
                        None => "i64".to_string(),
                    };
                    consts.push(format!("    const {}: {rust_type} = {val};\n", c.name.value));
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
        let class_attr = if file.is_tool {
            format!("#[class(tool, base = {base})]")
        } else {
            format!("#[class(base = {base})]")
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

        // ── Onready fields ─────────────────────────────────────────────────────
        let onready_fields: Vec<&ClassVar> = fields.iter()
            .filter(|f| f.annotations.iter().any(|a| matches!(a, Annotation::OnReady)))
            .copied()
            .collect();

        let onready_stmts: Vec<String> = onready_fields.iter().map(|f| {
            match &f.default_value {
                Some(e) if matches!(e.kind, ExprKind::GetNode(_)) => {
                    if let ExprKind::GetNode(path) = &e.kind {
                        let type_name = match &f.inferred_type {
                            Some(InferredType::Class(name)) => name.clone(),
                            _ => f.type_hint.as_ref().map(|t| t.name().to_string()).unwrap_or("Node".to_string()),
                        };
                        format!("self.{} = Some(self.base().get_node_as::<{type_name}>(\"{}\"))", f.name.value, path.value)
                    } else {
                        format!("self.{} = None", f.name.value)
                    }
                }
                _ => format!("self.{} = None", f.name.value),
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
            let trait_name = virtual_methods
                .first()
                .and_then(|f| f.virtual_trait.as_deref())
                .unwrap_or(&format!("I{base}"))
                .to_string();
            out.push_str(&format!("\nimpl {trait_name} for {struct_name} {{\n"));
            // fn init() — emit when any non-onready field has a default value
            if fields_with_defaults {
                let non_onready: Vec<&ClassVar> = fields.iter().filter(|f| !is_onready(*f)).copied().collect();
                let init_str = self.gen_init(base, &non_onready);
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
        let has_godot_api = !signals.is_empty() || !public_methods.is_empty()
            || !consts.is_empty() || !property_method_strs.is_empty();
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
            for c in &consts {
                out.push_str(c);
            }
            for pm in &property_method_strs {
                out.push_str(pm);
            }
            out.push_str("}\n");
        }

        // ── Plain impl (private non-virtual methods) ───────────────────────────
        if !private_methods.is_empty() {
            out.push_str(&format!("\nimpl {struct_name} {{\n"));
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

        // crate_deps: track user-class field types that are in the transpile set
        if let InferredType::Class(name) = &inferred_type {
            if self.transpile_names.contains(name) {
                self.crate_deps.insert(name.clone());
            }
        }

        let is_onready = field.annotations.iter().any(|a| matches!(a, Annotation::OnReady));
        let rust_type_raw = self.type_map.map_type(&inferred_type);
        let rust_type = if is_onready {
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
            let value = match &field.default_value {
                Some(e) => {
                    let e = e.clone();
                    self.gen_expr(&e)
                }
                None => "Default::default()".to_string(),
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

        let param_str = if params.is_empty() {
            String::new()
        } else {
            format!(", {params}")
        };
        format!("    #[signal]\n    fn {name}(&mut self{param_str});\n")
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
        let mut body = String::from("{\n");
        for stmt in &func.body {
            let s = self.gen_stmt(stmt);
            if !s.is_empty() {
                body.push_str(&format!("        {s};\n"));
            }
        }
        body.push_str("    }");
        body
    }

    fn gen_virtual_method(&mut self, func: &Func) -> String {
        let name = func.name.value.trim_start_matches('_');
        let params = self.method_params(func, true);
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
        let params = self.method_params(func, true);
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
                let init = vd
                    .initializer
                    .as_ref()
                    .map(|e| format!(" = {}", self.gen_expr(e)))
                    .unwrap_or_default();
                format!("let {}{}", vd.name.value, init)
            }
            StmtKind::Assign(a) => {
                format!("{} = {}", self.gen_expr(&a.target), self.gen_expr(&a.value))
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
                let op = match a.op {
                    AugAssignOp::Add => "+=",
                    AugAssignOp::Sub => "-=",
                    AugAssignOp::Mul => "*=",
                    AugAssignOp::Div => "/=",
                    AugAssignOp::Mod => "%=",
                    AugAssignOp::BitAnd => "&=",
                    AugAssignOp::BitOr => "|=",
                    AugAssignOp::BitXor => "^=",
                    AugAssignOp::Shl => "<<=",
                    AugAssignOp::Shr => ">>=",
                };
                format!("{} {op} {}", self.gen_expr(&a.target), self.gen_expr(&a.value))
            }
            StmtKind::If(if_stmt) => {
                let cond = self.gen_expr(&if_stmt.condition);
                let then_stmts: Vec<Stmt> = if_stmt.then_body.clone();
                let elif_branches: Vec<_> = if_stmt.elif_branches.clone();
                let else_body: Option<Vec<Stmt>> = if_stmt.else_body.clone();
                let then_block = self.gen_body(&then_stmts);
                let mut out = format!("if {cond} {then_block}");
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
                let body_stmts: Vec<Stmt> = for_stmt.body.clone();
                let body_block = self.gen_body(&body_stmts);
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

    /// Track a user-class type as a crate dependency if it's in the transpile set.
    fn track_class_dep(&mut self, ty: &InferredType) {
        if let InferredType::Class(name) = ty {
            if self.transpile_names.contains(name) {
                self.crate_deps.insert(name.clone());
            }
        }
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
            format!("{{ {} }}", parts.join("; "))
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
            ExprKind::Name(n) => n.clone(),
            ExprKind::SelfExpr => "self".to_string(),
            ExprKind::SuperExpr => "self.base()".to_string(),
            ExprKind::Attribute(obj, field) => {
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
                let arg_exprs: Vec<String> = args.iter().map(|a| self.gen_expr(a)).collect();
                let arg_types: Vec<InferredType> = args
                    .iter()
                    .map(|a| a.inferred_type.clone().unwrap_or(InferredType::Variant))
                    .collect();

                match &callee.kind {
                    ExprKind::Name(name) => {
                        let name = name.clone();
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
                        // 3. Emit verbatim
                        format!("{name}({})", arg_exprs.join(", "))
                    }
                    ExprKind::Attribute(receiver, method) => {
                        // super.method(args) → self.base_mut().method(args)
                        if let ExprKind::SuperExpr = &receiver.kind {
                            let method_name = method.value.trim_start_matches('_').to_string();
                            return format!("self.base_mut().{}({})", method_name, arg_exprs.join(", "));
                        }

                        let receiver_str = self.gen_expr(receiver);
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
                            return substitute_args_with_self(&mapped.expression, &receiver_str, &arg_exprs);
                        }
                        format!("{receiver_str}.{method_name}({})", arg_exprs.join(", "))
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
                match op {
                    BinOp::Add => format!("{l} + {r}"),
                    BinOp::Sub => format!("{l} - {r}"),
                    BinOp::Mul => format!("{l} * {r}"),
                    BinOp::Div => format!("{l} / {r}"),
                    BinOp::Mod => format!("{l} % {r}"),
                    BinOp::Eq => format!("{l} == {r}"),
                    BinOp::Ne => format!("{l} != {r}"),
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
                        format!("{l}.is_instance_of::<{type_name}>()")
                    }
                    BinOp::IsNot => {
                        let type_name = match &rhs.kind {
                            ExprKind::Name(n) => n.clone(),
                            _ => r.clone(),
                        };
                        format!("!{l}.is_instance_of::<{type_name}>()")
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
                                    _ => format!("{l}.cast::<{type_name}>()")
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
                    UnaryOp::Not | UnaryOp::BitNot => format!("!{inner}"),
                }
            }
            ExprKind::Await(e) => {
                // await callable.call() falls through to the general co_await! path
                // P3: own-signal await — emit self.base().to_gd().signal_name()
                if let ExprKind::Name(n) = &e.kind {
                    let n = n.clone();
                    if self.signal_names.contains(&n) {
                        self.add_import("use gdext_coroutines::prelude::*;".to_string());
                        self.external_crate_deps.insert(("gdext_coroutines".to_string(), "0.1".to_string()));
                        return format!("co_await!(self.base().to_gd().{n}())");
                    }
                }
                // General case: co_await!(expr)
                let inner = self.gen_expr(e);
                self.add_import("use gdext_coroutines::prelude::*;".to_string());
                self.external_crate_deps.insert(("gdext_coroutines".to_string(), "0.1".to_string()));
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
                // Treat as implicit self.base().get_node_as::<Node>("path")
                let path_arg = format!("\"{}\"", path.value);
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
                    format!("self.base().get_node_as::<Node>(\"{}\")", path.value)
                }
            }
            ExprKind::UniqueNode(path) => {
                format!("self.base().get_node_as::<Node>(\"%{}\")", path.value)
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
            out.push_str(&format!("\nimpl {trait_name} for {name} {{\n"));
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
