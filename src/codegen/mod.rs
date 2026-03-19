//! Code Generator — traverses a fully-annotated `ast::File` and emits target-language
//! source text.
//!
//! See `docs/api/codegen.md` for the full API specification.

use std::collections::HashSet;
use crate::ast::{
    File, Item, ClassVar, Func, Signal, Annotation,
    Stmt, StmtKind, Expr, ExprKind, BinOp, UnaryOp, AugAssignOp,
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
        Generator {
            type_map,
            api_map,
            transpile_names,
            self_class,
            imports: Vec::new(),
            crate_deps: HashSet::new(),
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
        let mut virtual_methods: Vec<&Func> = Vec::new();
        let mut public_methods: Vec<&Func> = Vec::new();
        let mut private_methods: Vec<&Func> = Vec::new();
        let mut signals: Vec<&Signal> = Vec::new();
        let mut enums_src: Vec<String> = Vec::new();
        let mut consts: Vec<String> = Vec::new();

        // Pre-pass: generate enums and consts (no mutable state needed)
        for item in &file.items {
            match item {
                Item::Enum(e) => {
                    let mut s = format!("\nenum {} {{\n", e.name.value);
                    for variant in &e.variants {
                        s.push_str(&format!("    {},\n", variant.name.value));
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
                Item::ClassVar(v) => fields.push(v),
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
                Item::InnerClass(_) => {} // phase 1: skip inner classes
            }
        }

        // Always import godot prelude
        self.add_import("use godot::prelude::*;".to_string());

        let mut out = String::new();

        // ── Struct definition ──────────────────────────────────────────────────
        out.push_str(&format!(
            "#[derive(GodotClass)]\n#[class(base = {base})]\npub struct {struct_name} {{\n    #[base]\n    base: Base<{base}>,\n"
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

        // ── Virtual trait impl ─────────────────────────────────────────────────
        // Emit when there are virtual methods OR when the class has no methods
        // at all (still needs the impl block for a well-formed gdext class).
        let has_any_methods = !virtual_methods.is_empty()
            || !public_methods.is_empty()
            || !private_methods.is_empty();
        let fields_with_defaults: bool = fields.iter().any(|f| f.default_value.is_some());
        if !virtual_methods.is_empty() || !has_any_methods || fields_with_defaults {
            let trait_name = virtual_methods
                .first()
                .and_then(|f| f.virtual_trait.as_deref())
                .unwrap_or(&format!("I{base}"))
                .to_string();
            out.push_str(&format!("\nimpl {trait_name} for {struct_name} {{\n"));
            // fn init() — emit when any field has a default value
            if fields_with_defaults {
                let init_str = self.gen_init(base, &fields);
                out.push_str(&init_str);
            }
            // Collect method strings first to avoid borrow issues
            let method_strs: Vec<String> = virtual_methods
                .iter()
                .map(|f| self.gen_virtual_method(f))
                .collect();
            for s in method_strs {
                out.push_str(&s);
            }
            out.push_str("}\n");
        }

        // ── Godot API impl (signals + public methods + consts) ─────────────────
        let has_godot_api =
            !signals.is_empty() || !public_methods.is_empty() || !consts.is_empty();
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

        GeneratedSource {
            class_name,
            source: out,
            imports: self.imports.clone(),
            crate_deps: self.crate_deps.iter().cloned().collect(),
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

        let rust_type = self.type_map.map_type(&inferred_type);
        let mut out = String::new();

        for ann in &field.annotations {
            match ann {
                Annotation::Export
                | Annotation::ExportRange { .. }
                | Annotation::ExportEnum { .. } => {
                    out.push_str("    #[export]\n");
                }
                Annotation::OnReady => {
                    out.push_str("    #[onready]\n");
                }
                _ => {}
            }
        }

        out.push_str(&format!("    pub {}: {},\n", field.name.value, rust_type));

        // Scan default value for unsupported constructs (e.g. lambda)
        if let Some(dv) = &field.default_value {
            if let ExprKind::Lambda { .. } = &dv.kind {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: "lambda expression not yet supported as field default".to_string(),
                    span: dv.span.clone(),
                });
                out.push_str(
                    "    // TODO: unsupported default value (lambda expression)\n",
                );
            }
        }

        out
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
        }
        out.push_str("    #[func]\n");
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
            StmtKind::Match(_) => {
                "// TODO: match statement not yet supported".to_string()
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
            ExprKind::StringLit(s) => format!("\"{s}\""),
            ExprKind::BoolLit(b) => b.to_string(),
            ExprKind::Null => "None".to_string(),
            ExprKind::Name(n) => n.clone(),
            ExprKind::SelfExpr => "self".to_string(),
            ExprKind::SuperExpr => "super".to_string(),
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
                            return substitute_args(&mapped.expression, &arg_exprs);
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
                let l = self.gen_expr(lhs);
                let r = self.gen_expr(rhs);
                let op_str = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Mod => "%",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Gt => ">",
                    BinOp::Le => "<=",
                    BinOp::Ge => ">=",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                    BinOp::BitAnd => "&",
                    BinOp::BitOr => "|",
                    BinOp::BitXor => "^",
                    BinOp::Shl => "<<",
                    BinOp::Shr => ">>",
                    BinOp::Pow | BinOp::Is | BinOp::IsNot | BinOp::In | BinOp::NotIn | BinOp::As => {
                        return format!("/* TODO: unsupported binary op */")
                    }
                };
                format!("{l} {op_str} {r}")
            }
            ExprKind::UnaryOp(op, e) => {
                let inner = self.gen_expr(e);
                match op {
                    UnaryOp::Neg => format!("-{inner}"),
                    UnaryOp::Not | UnaryOp::BitNot => format!("!{inner}"),
                }
            }
            ExprKind::Await(e) => {
                let inner = self.gen_expr(e);
                format!("{inner}.await")
            }
            ExprKind::Ternary { condition, then_expr, else_expr } => {
                let cond = self.gen_expr(condition);
                let then = self.gen_expr(then_expr);
                let els = self.gen_expr(else_expr);
                format!("if {cond} {{ {then} }} else {{ {els} }}")
            }
            ExprKind::Lambda { .. } => {
                self.errors.push(CodegenError::UnsupportedConstruct {
                    description: "lambda expression not yet supported".to_string(),
                    span: expr.span.clone(),
                });
                "// TODO: lambda expression not yet supported".to_string()
            }
            ExprKind::Array(items) => {
                let items: Vec<_> = items.iter().map(|e| self.gen_expr(e)).collect();
                format!("vec![{}]", items.join(", "))
            }
            ExprKind::Dict(_) => {
                "/* TODO: dict literal */".to_string()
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
}

// ── Utilities ─────────────────────────────────────────────────────────────────

/// Replace `{0}`, `{1}`, … placeholders in `template` with the corresponding
/// elements of `args`.
fn substitute_args(template: &str, args: &[String]) -> String {
    let mut result = template.to_string();
    for (i, arg) in args.iter().enumerate() {
        result = result.replace(&format!("{{{i}}}"), arg);
    }
    result
}
