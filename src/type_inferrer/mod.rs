//! Type Inferrer — annotates a parsed `ast::File` with `InferredType` values and
//! populates `is_virtual` / `virtual_trait` on every `Func`.
//!
//! See `docs/api/type-inferrer.md` for the full API specification.

use std::collections::{HashMap, HashSet};
use crate::ast::{
    File, Item, ClassVar, Func, Param, Const,
    Stmt, StmtKind, Expr, ExprKind, BinOp, UnaryOp, TypeExpr,
    VarDecl, ForStmt, MatchPattern, MatchArm, IfStmt, ElifBranch,
    WhileStmt, MatchStmt, AssignStmt, AugAssignStmt,
};
use crate::class_registry::ClassRegistry;
use crate::scene_map::SceneMap;
use crate::shared::{Diagnostic, InferredType, Span, TypeEnv, TypeEnvBuilder};

#[cfg(test)]
mod tests;

// ── TypeError ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    UnknownName {
        name: String,
        span: Span,
    },
    UnknownMember {
        ty: InferredType,
        member: String,
        span: Span,
    },
    ArityMismatch {
        func_name: String,
        expected: usize,
        found: usize,
        span: Span,
    },
    UnknownType {
        name: String,
        span: Span,
    },
    InferenceCycle {
        names: Vec<String>,
        span: Span,
    },
}

impl TypeError {
    pub fn into_diagnostic(self) -> Diagnostic {
        match &self {
            TypeError::UnknownName { name, span } => {
                Diagnostic::error(format!("Unknown name: {name}"), span.clone())
            }
            TypeError::UnknownMember { ty: _, member, span } => {
                Diagnostic::error(format!("Unknown member: {member}"), span.clone())
            }
            TypeError::ArityMismatch { func_name, expected, found, span } => {
                Diagnostic::error(
                    format!("Arity mismatch for '{func_name}': expected {expected}, found {found}"),
                    span.clone(),
                )
            }
            TypeError::UnknownType { name, span } => {
                // UnknownType is a warning, not an error
                Diagnostic::warning(format!("Unknown type: {name}"), span.clone())
            }
            TypeError::InferenceCycle { names, span } => {
                Diagnostic::error(format!("Inference cycle: {:?}", names), span.clone())
            }
        }
    }

    pub fn span(&self) -> &Span {
        match self {
            TypeError::UnknownName { span, .. } => span,
            TypeError::UnknownMember { span, .. } => span,
            TypeError::ArityMismatch { span, .. } => span,
            TypeError::UnknownType { span, .. } => span,
            TypeError::InferenceCycle { span, .. } => span,
        }
    }
}

// ── InferResult ───────────────────────────────────────────────────────────────

pub struct InferResult {
    pub file: File,
    pub type_env: TypeEnv,
    pub diagnostics: Vec<Diagnostic>,
}

// ── infer() ───────────────────────────────────────────────────────────────────

pub fn infer(file: File, registry: &ClassRegistry) -> InferResult {
    infer_with_scene_map(file, registry, None)
}

pub fn infer_with_scene_map(
    file: File,
    registry: &ClassRegistry,
    scene_map: Option<&SceneMap>,
) -> InferResult {
    let mut ctx = Inferrer::new(registry, scene_map);
    let file = ctx.process_file(file);
    InferResult {
        file,
        type_env: ctx.env_builder.build(),
        diagnostics: ctx.diagnostics,
    }
}

// ── Inferrer ──────────────────────────────────────────────────────────────────

struct Inferrer<'a> {
    registry: &'a ClassRegistry,
    scene_map: Option<&'a SceneMap>,
    diagnostics: Vec<Diagnostic>,
    class_name: Option<String>,
    extends: Option<String>,
    /// Class-level field types (class vars)
    field_types: HashMap<String, InferredType>,
    /// Function signatures: name → (param_types, return_type)
    func_sigs: HashMap<String, (Vec<InferredType>, InferredType)>,
    env_builder: TypeEnvBuilder,
    /// Stack of local variable scopes (one per nested block/function)
    local_scopes: Vec<HashMap<String, InferredType>>,
    /// Names of enums declared in this file (user-defined enums)
    local_enums: HashSet<String>,
}

impl<'a> Inferrer<'a> {
    fn new(registry: &'a ClassRegistry, scene_map: Option<&'a SceneMap>) -> Self {
        Inferrer {
            registry,
            scene_map,
            diagnostics: vec![],
            class_name: None,
            extends: None,
            field_types: HashMap::new(),
            func_sigs: HashMap::new(),
            env_builder: TypeEnvBuilder::new(),
            local_scopes: vec![],
            local_enums: HashSet::new(),
        }
    }

    // ── File processing ───────────────────────────────────────────────────────

    fn process_file(&mut self, file: File) -> File {
        // Extract class metadata
        if let Some(ref cn) = file.class_name {
            self.class_name = Some(cn.value.clone());
        }
        if let Some(ref ext) = file.extends {
            self.extends = Some(ext.value.clone());
        }

        // Validate extends
        if let Some(ref base) = self.extends.clone() {
            if !self.registry.is_known(base) {
                let span = file.extends.as_ref().unwrap().span.clone();
                self.diagnostics.push(Diagnostic::error(
                    format!("Unknown base class: {base}"),
                    span,
                ));
            }
        }

        let is_tool = file.is_tool;
        let is_abstract = file.is_abstract;
        let is_static_unload = file.is_static_unload;

        // Pre-pass 0: collect user-defined enum names so attribute access on them
        // (e.g. State.WALKING) is typed as UserEnum rather than Variant.
        for item in &file.items {
            if let Item::Enum(e) = item {
                self.local_enums.insert(e.name.value.clone());
            }
        }

        // Pre-pass 1: collect explicitly annotated function signatures
        for item in &file.items {
            if let Item::Func(func) = item {
                let params: Vec<InferredType> = func.params.iter()
                    .map(|p| p.type_hint.as_ref()
                        .map(|th| self.resolve_type_pure(th))
                        .unwrap_or(InferredType::Variant))
                    .collect();
                let ret = func.return_type.as_ref()
                    .map(|rt| self.resolve_type_pure(rt))
                    .unwrap_or(InferredType::Void);
                self.func_sigs.insert(func.name.value.clone(), (params, ret));
            }
        }

        // Pre-pass 2: collect explicitly annotated class var types
        for item in &file.items {
            if let Item::ClassVar(var) = item {
                if let Some(ref th) = var.type_hint {
                    let ty = self.resolve_type_pure(th);
                    self.field_types.insert(var.name.value.clone(), ty);
                }
            }
        }

        // Main pass: process all items
        let span = file.span.clone();
        let class_name = file.class_name.clone();
        let extends = file.extends.clone();
        let items: Vec<Item> = file.items.into_iter()
            .map(|item| self.process_item(item))
            .collect();

        File { span, class_name, extends, items, is_tool, is_abstract, is_static_unload }
    }

    // ── Type resolution ───────────────────────────────────────────────────────

    /// Resolve a TypeExpr without emitting diagnostics (for pre-passes).
    fn resolve_type_pure(&self, te: &TypeExpr) -> InferredType {
        match te {
            TypeExpr::Named(s) => self.resolve_name_pure(&s.value),
            TypeExpr::Parameterized(s, params) => {
                if s.value == "Array" && params.len() == 1 {
                    InferredType::TypedArray(Box::new(self.resolve_type_pure(&params[0])))
                } else {
                    self.resolve_name_pure(&s.value)
                }
            }
        }
    }

    fn resolve_name_pure(&self, name: &str) -> InferredType {
        if let Some(ty) = builtin_type(name) { return ty; }
        if self.registry.is_known(name) {
            InferredType::Class(name.to_string())
        } else {
            InferredType::Variant
        }
    }

    /// Resolve a TypeExpr, emitting a warning diagnostic for unknown types.
    fn resolve_type(&mut self, te: &TypeExpr) -> InferredType {
        match te {
            TypeExpr::Named(s) => self.resolve_name(&s.value, &s.span),
            TypeExpr::Parameterized(s, params) => {
                if s.value == "Array" && params.len() == 1 {
                    let elem = self.resolve_type(&params[0]);
                    InferredType::TypedArray(Box::new(elem))
                } else {
                    self.resolve_name(&s.value, &s.span)
                }
            }
        }
    }

    fn resolve_name(&mut self, name: &str, span: &Span) -> InferredType {
        if let Some(ty) = builtin_type(name) { return ty; }
        if self.registry.is_known(name) {
            return InferredType::Class(name.to_string());
        }
        self.diagnostics.push(Diagnostic::warning(
            format!("Unknown type: {name}"),
            span.clone(),
        ));
        InferredType::Variant
    }

    /// Like `resolve_name` but for explicit `as TypeName` casts: preserves the
    /// user-stated class name even when unknown (so cross-file types are usable when
    /// all scripts are compiled together). Falls back to `Variant` only for primitives.
    fn resolve_type_name(&mut self, name: &str) -> InferredType {
        if let Some(ty) = builtin_type(name) { return ty; }
        // Treat any uppercase name as a class — known or not — since the user explicitly cast to it.
        InferredType::Class(name.to_string())
    }

    /// Resolve a node path like "UserInterface/Retry" or "Player" to a class name.
    ///
    /// Priority:
    /// 1. Scene map exact lookup (most accurate — uses actual scene data)
    /// 2. Last path segment is a known Godot class name (heuristic)
    /// 3. Fall back to "Node"
    fn resolve_node_path_class(&self, path: &str) -> String {
        if let Some(map) = self.scene_map {
            if let Some(class) = map.get_class(path) {
                return class.to_string();
            }
        }
        let last = path.rsplit('/').next().unwrap_or(path);
        if self.registry.is_known(last) { last.to_string() } else { "Node".to_string() }
    }

    /// For an explicit `get_node(^"path")` call, extract the path string from the
    /// argument and look it up in the scene map.  Returns `None` if no scene map
    /// is loaded or the path is unknown.
    fn resolve_getnode_call_type(&self, args: &[Expr]) -> Option<String> {
        let first = args.first()?;
        let path = match &first.kind {
            ExprKind::NodePathLit(s) | ExprKind::StringNameLit(s) | ExprKind::StringLit(s) => s.clone(),
            _ => return None,
        };
        let class = self.resolve_node_path_class(&path);
        if class == "Node" { None } else { Some(class) }
    }

    // ── Item processing ───────────────────────────────────────────────────────

    fn process_item(&mut self, item: Item) -> Item {
        match item {
            Item::ClassVar(var)     => Item::ClassVar(self.process_class_var(var)),
            Item::Func(func)        => Item::Func(self.process_func(func)),
            Item::Const(c)          => Item::Const(self.process_const(c)),
            Item::Signal(s)         => Item::Signal(s),
            Item::Enum(e)           => Item::Enum(e),
            Item::InnerClass(ic)    => Item::InnerClass(self.process_inner_class(ic)),
        }
    }

    fn process_inner_class(&mut self, mut ic: crate::ast::InnerClass) -> crate::ast::InnerClass {
        // Save outer class state that the inner class needs its own copy of
        let saved_extends = self.extends.clone();
        let saved_field_types = std::mem::take(&mut self.field_types);
        let saved_func_sigs = std::mem::take(&mut self.func_sigs);

        // Set inner class extends so detect_virtual works against the right base
        self.extends = ic.extends.as_ref().map(|s| s.value.clone());

        // Pre-pass 1: collect field types from ClassVar items
        for item in &ic.items {
            if let Item::ClassVar(var) = item {
                if let Some(ref th) = var.type_hint {
                    let ty = self.resolve_type_pure(th);
                    self.field_types.insert(var.name.value.clone(), ty);
                }
            }
        }

        // Pre-pass 2: collect function signatures
        for item in &ic.items {
            if let Item::Func(func) = item {
                let params: Vec<InferredType> = func.params.iter()
                    .map(|p| p.type_hint.as_ref()
                        .map(|th| self.resolve_type_pure(th))
                        .unwrap_or(InferredType::Variant))
                    .collect();
                let ret = func.return_type.as_ref()
                    .map(|rt| self.resolve_type_pure(rt))
                    .unwrap_or(InferredType::Void);
                self.func_sigs.insert(func.name.value.clone(), (params, ret));
            }
        }

        // Main pass: process all items (ClassVar and Func get annotated)
        ic.items = ic.items.into_iter().map(|item| self.process_item(item)).collect();

        // Restore outer class state
        self.extends = saved_extends;
        self.field_types = saved_field_types;
        self.func_sigs = saved_func_sigs;

        ic
    }

    fn process_class_var(&mut self, mut var: ClassVar) -> ClassVar {
        let init_ann = var.default_value.take().map(|e| self.annotate_expr(e));

        let is_export_annotated = var.annotations.iter().any(|a| matches!(a,
            crate::ast::Annotation::Export
            | crate::ast::Annotation::ExportRange { .. }
            | crate::ast::Annotation::ExportEnum { .. }
            | crate::ast::Annotation::ExportGroup(_)
            | crate::ast::Annotation::ExportSubgroup(_)
            | crate::ast::Annotation::ExportFlags(_)
            | crate::ast::Annotation::ExportMultiline
            | crate::ast::Annotation::ExportPlaceholder(_)
            | crate::ast::Annotation::ExportFile
            | crate::ast::Annotation::ExportDir
            | crate::ast::Annotation::ExportGlobalFile
            | crate::ast::Annotation::ExportGlobalDir
        ));
        let ty = if let Some(ref th) = var.type_hint {
            let resolved = self.resolve_type(th);
            // Wrap in Optional when:
            // - the default value is a null literal, OR
            // - the field has @export and the type is a Godot class (exported Gd<T> fields must be Option<Gd<T>>)
            if let InferredType::Class(_) = &resolved {
                if matches!(init_ann.as_ref().map(|e| &e.kind), Some(ExprKind::Null))
                    || is_export_annotated
                {
                    InferredType::Optional(Box::new(resolved))
                } else {
                    resolved
                }
            } else {
                resolved
            }
        } else if let Some(ref init) = init_ann {
            init.inferred_type.clone().unwrap_or(InferredType::Variant)
        } else {
            InferredType::Variant
        };

        var.default_value = init_ann;
        var.inferred_type = Some(ty.clone());
        self.field_types.insert(var.name.value.clone(), ty.clone());
        self.env_builder.insert_field(var.name.value.clone(), ty);

        // Infer types in getter body
        if let Some(getter_body) = var.getter.take() {
            var.getter = Some(getter_body.into_iter().map(|s| self.process_stmt(s)).collect());
        }

        // Infer types in setter body
        if let Some((param_name, setter_body)) = var.setter.take() {
            let annotated_body = setter_body.into_iter().map(|s| self.process_stmt(s)).collect();
            var.setter = Some((param_name, annotated_body));
        }

        var
    }

    fn process_const(&mut self, mut c: Const) -> Const {
        let value_ann = self.annotate_expr(c.value);
        let ty = if let Some(ref th) = c.type_hint {
            self.resolve_type(th)
        } else {
            value_ann.inferred_type.clone().unwrap_or(InferredType::Variant)
        };
        c.value = value_ann;
        c.inferred_type = Some(ty.clone());
        self.field_types.insert(c.name.value.clone(), ty);
        c
    }

    fn process_func(&mut self, mut func: Func) -> Func {
        // Annotate params
        let params: Vec<Param> = func.params.into_iter().map(|mut p| {
            let ty = p.type_hint.as_ref()
                .map(|th| self.resolve_type(th))
                .unwrap_or(InferredType::Variant);
            p.inferred_type = Some(ty);
            p
        }).collect();

        // Return type
        let ret_ty = func.return_type.as_ref()
            .map(|rt| self.resolve_type(rt))
            .unwrap_or(InferredType::Void);

        // Virtual method detection
        let (is_virtual, virtual_trait) = self.detect_virtual(&func.name.value);

        // Update func_sigs and env_builder with resolved types
        let param_types: Vec<InferredType> = params.iter()
            .map(|p| p.inferred_type.clone().unwrap_or(InferredType::Variant))
            .collect();
        self.func_sigs.insert(func.name.value.clone(), (param_types.clone(), ret_ty.clone()));
        self.env_builder.insert_func(func.name.value.clone(), param_types.clone(), ret_ty.clone());

        // Process body inside a new local scope
        self.local_scopes.push(HashMap::new());
        for p in &params {
            if let Some(ref ty) = p.inferred_type {
                self.set_local(p.name.value.clone(), ty.clone());
            }
        }
        // Override delta param type for physics/process virtual methods (it's f64 in gdext)
        match func.name.value.as_str() {
            "_physics_process" | "_process" => {
                if let Some(p) = params.first() {
                    self.set_local(p.name.value.clone(), InferredType::Float);
                }
            }
            _ => {}
        }
        let body: Vec<Stmt> = func.body.into_iter().map(|s| self.process_stmt(s)).collect();
        self.local_scopes.pop();

        func.params = params;
        func.inferred_return_type = Some(ret_ty);
        func.is_virtual = is_virtual;
        func.virtual_trait = virtual_trait;
        func.body = body;
        func
    }

    fn detect_virtual(&self, func_name: &str) -> (bool, Option<String>) {
        if let Some(ref base) = self.extends {
            if self.registry.is_virtual_method(base, func_name) {
                return (true, Some(format!("I{base}")));
            }
        }
        (false, None)
    }

    // ── Statement processing ──────────────────────────────────────────────────

    fn process_stmt(&mut self, stmt: Stmt) -> Stmt {
        let span = stmt.span.clone();
        let kind = match stmt.kind {
            StmtKind::Pass      => StmtKind::Pass,
            StmtKind::Break     => StmtKind::Break,
            StmtKind::Continue  => StmtKind::Continue,
            StmtKind::Breakpoint => StmtKind::Breakpoint,
            StmtKind::Assert { condition, message } => StmtKind::Assert {
                condition: self.annotate_expr(condition),
                message: message.map(|m| self.annotate_expr(m)),
            },
            StmtKind::Return(None) => StmtKind::Return(None),
            StmtKind::Return(Some(e)) => StmtKind::Return(Some(self.annotate_expr(e))),
            StmtKind::ExprStmt(e) => StmtKind::ExprStmt(self.annotate_expr(e)),
            StmtKind::VarDecl(d)  => StmtKind::VarDecl(self.process_var_decl(d)),
            StmtKind::Assign(a)   => StmtKind::Assign(self.process_assign(a)),
            StmtKind::AugAssign(a) => StmtKind::AugAssign(self.process_aug_assign(a)),
            StmtKind::ChainedAssign { targets, value } => StmtKind::ChainedAssign {
                targets: targets.into_iter().map(|t| self.annotate_expr(t)).collect(),
                value: self.annotate_expr(value),
            },
            StmtKind::If(s)    => StmtKind::If(self.process_if(s)),
            StmtKind::While(s) => StmtKind::While(self.process_while(s)),
            StmtKind::For(s)   => StmtKind::For(self.process_for(s)),
            StmtKind::Match(s) => StmtKind::Match(self.process_match(s)),
        };
        Stmt { span, kind }
    }

    fn process_var_decl(&mut self, mut d: VarDecl) -> VarDecl {
        let init_ann = d.initializer.take().map(|e| self.annotate_expr(e));
        let ty = if let Some(ref th) = d.type_hint {
            self.resolve_type(th)
        } else if let Some(ref init) = init_ann {
            init.inferred_type.clone().unwrap_or(InferredType::Variant)
        } else {
            InferredType::Variant
        };
        d.initializer = init_ann;
        d.inferred_type = Some(ty.clone());
        self.set_local(d.name.value.clone(), ty.clone());
        self.env_builder.insert_local(d.name.value.clone(), ty);
        d
    }

    fn process_assign(&mut self, a: AssignStmt) -> AssignStmt {
        AssignStmt {
            target: self.annotate_expr(a.target),
            value: self.annotate_expr(a.value),
        }
    }

    fn process_aug_assign(&mut self, a: AugAssignStmt) -> AugAssignStmt {
        AugAssignStmt {
            target: self.annotate_expr(a.target),
            op: a.op,
            value: self.annotate_expr(a.value),
        }
    }

    fn process_if(&mut self, s: IfStmt) -> IfStmt {
        let condition = self.annotate_expr(s.condition);

        // Derive shadow bindings for then/else bodies from the condition.
        let (then_narrowings, else_narrowings) = self.extract_narrowings(&condition);

        // Then-body runs with narrowed bindings in a new scope.
        self.local_scopes.push(then_narrowings);
        let then_body = s.then_body.into_iter().map(|st| self.process_stmt(st)).collect();
        self.local_scopes.pop();

        // Elif branches get no narrowing from the outer condition.
        let elif_branches = s.elif_branches.into_iter().map(|b| ElifBranch {
            span: b.span,
            condition: self.annotate_expr(b.condition),
            body: b.body.into_iter().map(|st| self.process_stmt(st)).collect(),
        }).collect();

        // Else-body runs with inverse (else) narrowings in a new scope.
        let else_body = s.else_body.map(|stmts| {
            self.local_scopes.push(else_narrowings);
            let body = stmts.into_iter().map(|st| self.process_stmt(st)).collect();
            self.local_scopes.pop();
            body
        });

        IfStmt { condition, then_body, elif_branches, else_body }
    }

    /// Inspect an already-annotated condition expression and return shadow bindings
    /// to apply inside the then-body (first return) and else-body (second return).
    ///
    /// Handles:
    ///   `x is T`       → then: x → Class("T")
    ///   `x is not T`   → else: x → Class("T")
    ///   `x != null`    → then: x → unwrapped inner type (if x is Optional)
    ///   `x == null`    → else: x → unwrapped inner type (if x is Optional)
    fn extract_narrowings(&self, cond: &Expr) -> (HashMap<String, InferredType>, HashMap<String, InferredType>) {
        let empty = HashMap::new;
        if let ExprKind::BinOp(lhs, op, rhs) = &cond.kind {
            match op {
                BinOp::Is => {
                    if let (ExprKind::Name(var), ExprKind::Name(ty_name)) = (&lhs.kind, &rhs.kind) {
                        let mut then_m = HashMap::new();
                        then_m.insert(var.clone(), InferredType::Class(ty_name.clone()));
                        return (then_m, empty());
                    }
                }
                BinOp::IsNot => {
                    if let (ExprKind::Name(var), ExprKind::Name(ty_name)) = (&lhs.kind, &rhs.kind) {
                        let mut else_m = HashMap::new();
                        else_m.insert(var.clone(), InferredType::Class(ty_name.clone()));
                        return (empty(), else_m);
                    }
                }
                BinOp::Ne => {
                    if matches!(rhs.kind, ExprKind::Null) {
                        if let ExprKind::Name(var) = &lhs.kind {
                            if let Some(InferredType::Optional(inner)) = &lhs.inferred_type {
                                let mut then_m = HashMap::new();
                                then_m.insert(var.clone(), *inner.clone());
                                return (then_m, empty());
                            }
                        }
                    }
                }
                BinOp::Eq => {
                    if matches!(rhs.kind, ExprKind::Null) {
                        if let ExprKind::Name(var) = &lhs.kind {
                            if let Some(InferredType::Optional(inner)) = &lhs.inferred_type {
                                let mut else_m = HashMap::new();
                                else_m.insert(var.clone(), *inner.clone());
                                return (empty(), else_m);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        (empty(), empty())
    }

    fn process_while(&mut self, s: WhileStmt) -> WhileStmt {
        WhileStmt {
            condition: self.annotate_expr(s.condition),
            body: s.body.into_iter().map(|st| self.process_stmt(st)).collect(),
        }
    }

    fn process_for(&mut self, s: ForStmt) -> ForStmt {
        let iterable = self.annotate_expr(s.iterable);
        let iter_ty = iterable.inferred_type.clone().unwrap_or(InferredType::Variant);
        let loop_var_ty = self.for_elem_type(&iterable, &iter_ty);

        self.local_scopes.push(HashMap::new());
        self.set_local(s.variable.value.clone(), loop_var_ty);
        let body = s.body.into_iter().map(|st| self.process_stmt(st)).collect();
        self.local_scopes.pop();

        ForStmt { variable: s.variable, type_hint: s.type_hint, iterable, body }
    }

    fn for_elem_type(&self, iterable_expr: &Expr, iter_ty: &InferredType) -> InferredType {
        // Special-case: range() → Int
        if let ExprKind::Call { callee, .. } = &iterable_expr.kind {
            if let ExprKind::Name(n) = &callee.kind {
                if n == "range" { return InferredType::Int; }
            }
        }
        self.subscript_elem_type(iter_ty)
    }

    fn process_match(&mut self, s: MatchStmt) -> MatchStmt {
        let value = self.annotate_expr(s.value);
        let value_ty = value.inferred_type.clone().unwrap_or(InferredType::Variant);
        let arms = s.arms.into_iter().map(|arm| {
            let pattern = self.annotate_pattern(arm.pattern, &value_ty);
            let guard = arm.guard.map(|g| self.annotate_expr(g));
            let body = arm.body.into_iter().map(|st| self.process_stmt(st)).collect();
            MatchArm { span: arm.span, pattern, guard, body }
        }).collect();
        MatchStmt { value, arms }
    }

    fn annotate_pattern(&self, pat: MatchPattern, value_ty: &InferredType) -> MatchPattern {
        match pat {
            MatchPattern::Binding { name, .. } =>
                MatchPattern::Binding { name, inferred_type: Some(value_ty.clone()) },
            MatchPattern::Array(pats) => {
                let elem = self.subscript_elem_type(value_ty);
                MatchPattern::Array(pats.into_iter()
                    .map(|p| self.annotate_pattern(p, &elem))
                    .collect())
            }
            other => other,
        }
    }

    // ── Expression annotation ─────────────────────────────────────────────────

    fn annotate_expr(&mut self, expr: Expr) -> Expr {
        let span = expr.span.clone();
        let (kind, ty) = self.annotate_kind(expr.kind, &span);
        Expr { span, inferred_type: Some(ty), kind }
    }

    fn annotate_kind(&mut self, kind: ExprKind, span: &Span) -> (ExprKind, InferredType) {
        match kind {
            ExprKind::IntLit(v)    => (ExprKind::IntLit(v),    InferredType::Int),
            ExprKind::FloatLit(v)  => (ExprKind::FloatLit(v),  InferredType::Float),
            ExprKind::StringLit(v) => (ExprKind::StringLit(v), InferredType::GdString),
            ExprKind::StringNameLit(v) => (ExprKind::StringNameLit(v), InferredType::StringName),
            ExprKind::NodePathLit(v) => (ExprKind::NodePathLit(v), InferredType::NodePath),
            ExprKind::BoolLit(v)   => (ExprKind::BoolLit(v),   InferredType::Bool),
            ExprKind::Null         => (ExprKind::Null,          InferredType::Variant),

            ExprKind::GetNode(s) => {
                let class = self.resolve_node_path_class(&s.value);
                (ExprKind::GetNode(s), InferredType::Class(class))
            }
            ExprKind::UniqueNode(s) => {
                let class = self.resolve_node_path_class(&s.value);
                (ExprKind::UniqueNode(s), InferredType::Class(class))
            }

            ExprKind::SelfExpr => {
                let ty = self.class_name.as_ref()
                    .map(|cn| InferredType::Class(cn.clone()))
                    .unwrap_or(InferredType::Class("Object".to_string()));
                (ExprKind::SelfExpr, ty)
            }

            ExprKind::SuperExpr => {
                let ty = self.extends.as_ref()
                    .map(|ext| InferredType::Class(ext.clone()))
                    .unwrap_or(InferredType::Class("Object".to_string()));
                (ExprKind::SuperExpr, ty)
            }

            ExprKind::Array(elems) => {
                let elems_ann: Vec<Expr> = elems.into_iter()
                    .map(|e| self.annotate_expr(e)).collect();
                (ExprKind::Array(elems_ann), InferredType::UntypedArray)
            }

            ExprKind::Dict(pairs) => {
                let pairs_ann: Vec<(Expr, Expr)> = pairs.into_iter()
                    .map(|(k, v)| (self.annotate_expr(k), self.annotate_expr(v)))
                    .collect();
                (ExprKind::Dict(pairs_ann), InferredType::Dictionary)
            }

            ExprKind::Lambda { params, body, is_coroutine } => {
                // Annotate lambda params (for correctness, not tested deeply)
                let params_ann: Vec<crate::ast::Param> = params.into_iter().map(|mut p| {
                    let ty = p.type_hint.as_ref()
                        .map(|th| self.resolve_type_pure(th))
                        .unwrap_or(InferredType::Variant);
                    p.inferred_type = Some(ty);
                    p
                }).collect();
                (ExprKind::Lambda { params: params_ann, body, is_coroutine }, InferredType::Callable)
            }

            ExprKind::Await(inner) => {
                let inner_ann = Box::new(self.annotate_expr(*inner));
                (ExprKind::Await(inner_ann), InferredType::Variant)
            }

            ExprKind::Name(name) => {
                let ty = self.lookup_name(&name, span);
                (ExprKind::Name(name), ty)
            }

            ExprKind::Attribute(obj, field) => {
                let obj_ann = Box::new(self.annotate_expr(*obj));
                let obj_ty = obj_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let attr_ty = self.lookup_attr(&obj_ty, &field.value, &field.span);
                (ExprKind::Attribute(obj_ann, field), attr_ty)
            }

            ExprKind::Subscript(obj, idx) => {
                let obj_ann = Box::new(self.annotate_expr(*obj));
                let idx_ann = Box::new(self.annotate_expr(*idx));
                let obj_ty = obj_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let elem_ty = self.subscript_elem_type(&obj_ty);
                (ExprKind::Subscript(obj_ann, idx_ann), elem_ty)
            }

            ExprKind::Slice { object, start, stop } => {
                let obj_ann = Box::new(self.annotate_expr(*object));
                let start_ann = start.map(|e| Box::new(self.annotate_expr(*e)));
                let stop_ann = stop.map(|e| Box::new(self.annotate_expr(*e)));
                // A slice of an array is still an array of the same element type.
                let result_ty = obj_ann.inferred_type.clone().unwrap_or(InferredType::UntypedArray);
                (ExprKind::Slice { object: obj_ann, start: start_ann, stop: stop_ann }, result_ty)
            }

            ExprKind::BinOp(lhs, op, rhs) => {
                // For `expr as TypeName`, the result type is the cast target.
                // If the RHS is an uppercase Name (a class name), use Class(name) directly.
                let cast_type = if op == BinOp::As {
                    if let ExprKind::Name(ref type_name) = rhs.kind {
                        if type_name.chars().next().map_or(false, |c| c.is_uppercase()) {
                            Some(self.resolve_type_name(type_name))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };
                let lhs_ann = Box::new(self.annotate_expr(*lhs));
                let rhs_ann = Box::new(self.annotate_expr(*rhs));
                let lty = lhs_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let rty = rhs_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let result_ty = cast_type.unwrap_or_else(|| infer_binop(&lty, &op, &rty));
                (ExprKind::BinOp(lhs_ann, op, rhs_ann), result_ty)
            }

            ExprKind::UnaryOp(op, inner) => {
                let inner_ann = Box::new(self.annotate_expr(*inner));
                let inner_ty = inner_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let result_ty = self.infer_unaryop(&op, &inner_ty, span);
                (ExprKind::UnaryOp(op, inner_ann), result_ty)
            }

            ExprKind::Ternary { condition, then_expr, else_expr } => {
                let cond_ann = Box::new(self.annotate_expr(*condition));
                let then_ann = Box::new(self.annotate_expr(*then_expr));
                let else_ann = Box::new(self.annotate_expr(*else_expr));
                let then_ty = then_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let else_ty = else_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let result_ty = if then_ty == else_ty {
                    then_ty
                } else {
                    self.diagnostics.push(Diagnostic::warning(
                        "Incompatible branch types, widening to Variant".to_string(),
                        span.clone(),
                    ));
                    InferredType::Variant
                };
                (ExprKind::Ternary { condition: cond_ann, then_expr: then_ann, else_expr: else_ann }, result_ty)
            }

            ExprKind::Call { callee, args, kwargs } => {
                let args_ann: Vec<Expr> = args.into_iter().map(|e| self.annotate_expr(e)).collect();
                let kwargs_ann: Vec<(String, Expr)> = kwargs.into_iter()
                    .map(|(k, v)| (k, self.annotate_expr(v))).collect();
                let arg_types: Vec<InferredType> = args_ann.iter()
                    .map(|e| e.inferred_type.clone().unwrap_or(InferredType::Variant))
                    .collect();

                let (callee_ann, mut ret_ty) = self.resolve_call(*callee, &arg_types, span);

                // Override return type for get_node(^"path") using scene map.
                if let ExprKind::Name(ref name) = callee_ann.kind {
                    if name == "get_node" || name == "get_node_or_null" {
                        if let Some(class) = self.resolve_getnode_call_type(&args_ann) {
                            ret_ty = InferredType::Class(class);
                        }
                    }
                }

                (ExprKind::Call {
                    callee: Box::new(callee_ann),
                    args: args_ann,
                    kwargs: kwargs_ann,
                }, ret_ty)
            }
        }
    }

    fn resolve_call(&mut self, callee: Expr, arg_types: &[InferredType], call_span: &Span) -> (Expr, InferredType) {
        let callee_span = callee.span.clone();
        match callee.kind {
            ExprKind::Name(name) => {
                // Check user-defined functions
                if let Some((params, ret)) = self.func_sigs.get(&name).cloned() {
                    if arg_types.len() != params.len() {
                        self.diagnostics.push(Diagnostic::error(
                            format!("Arity mismatch for '{}': expected {}, found {}",
                                name, params.len(), arg_types.len()),
                            call_span.clone(),
                        ));
                    }
                    let callee_ann = Expr { span: callee_span, inferred_type: Some(InferredType::Callable), kind: ExprKind::Name(name) };
                    return (callee_ann, ret);
                }
                // Check built-in functions
                if is_builtin(name.as_str()) {
                    let ret = builtin_ret(&name, arg_types);
                    let callee_ann = Expr { span: callee_span, inferred_type: Some(InferredType::Callable), kind: ExprKind::Name(name) };
                    return (callee_ann, ret);
                }
                // Check type constructors (e.g. NodePath("..."), Vector2(x, y))
                if let Some(ty) = builtin_type(&name) {
                    let callee_ann = Expr { span: callee_span, inferred_type: Some(InferredType::Callable), kind: ExprKind::Name(name) };
                    return (callee_ann, ty);
                }
                // Check methods of the extends class (implicit self-method calls like get_tree())
                if let Some(base) = self.extends.clone() {
                    if let Some(method) = self.registry.resolve_method(&base, &name) {
                        let ret = method.return_type.clone();
                        let callee_ann = Expr { span: callee_span, inferred_type: Some(InferredType::Callable), kind: ExprKind::Name(name) };
                        return (callee_ann, ret);
                    }
                    // Unknown but we have a base class — might be a user-defined method;
                    // return Variant without an error (GDScript is dynamic)
                    let callee_ann = Expr { span: callee_span, inferred_type: Some(InferredType::Variant), kind: ExprKind::Name(name) };
                    return (callee_ann, InferredType::Variant);
                }
                // Unknown function with no extends class — emit an error
                self.diagnostics.push(Diagnostic::error(
                    format!("Unknown name: {name}"),
                    callee_span.clone(),
                ));
                let callee_ann = Expr { span: callee_span, inferred_type: Some(InferredType::Variant), kind: ExprKind::Name(name) };
                (callee_ann, InferredType::Variant)
            }
            ExprKind::Attribute(obj, method_name) => {
                // Method call: resolve return type from the registry.
                let obj_ann = Box::new(self.annotate_expr(*obj));
                let obj_ty = obj_ann.inferred_type.clone().unwrap_or(InferredType::Variant);
                let ret_ty = self.resolve_method_return(&obj_ty, &method_name.value);
                let callee_ann = Expr {
                    span: callee_span,
                    inferred_type: Some(InferredType::Callable),
                    kind: ExprKind::Attribute(obj_ann, method_name),
                };
                (callee_ann, ret_ty)
            }

            other => {
                // Complex callee (e.g. subscript call) — annotate normally, return Variant.
                let callee_ann = self.annotate_expr(Expr { span: callee_span, inferred_type: None, kind: other });
                (callee_ann, InferredType::Variant)
            }
        }
    }

    // ── Name / attribute lookup ───────────────────────────────────────────────

    fn lookup_name(&mut self, name: &str, span: &Span) -> InferredType {
        // Local scopes (top to bottom)
        for scope in self.local_scopes.iter().rev() {
            if let Some(ty) = scope.get(name) {
                return ty.clone();
            }
        }
        // Class fields
        if let Some(ty) = self.field_types.get(name) {
            return ty.clone();
        }
        // Function names
        if self.func_sigs.contains_key(name) {
            return InferredType::Callable;
        }
        // Built-ins
        if is_builtin(name) {
            return InferredType::Callable;
        }
        // GDScript float constants
        if matches!(name, "PI" | "TAU" | "INF" | "NAN") {
            return InferredType::Float;
        }
        // User-defined enum names used as type-name receivers (e.g. State in State.WALKING)
        if self.local_enums.contains(name) {
            return InferredType::Class(name.to_string());
        }
        // Type constructors / class names used as values (e.g. `Node.new()`, `NodePath`)
        if builtin_type(name).is_some() || self.registry.is_known(name) {
            return InferredType::Class(name.to_string());
        }
        // Inherited instance properties from the base class (e.g. velocity on CharacterBody2D)
        if let Some(ref base_class) = self.extends.clone() {
            if let Some(prop) = self.registry.resolve_property(base_class, name) {
                return prop.ty.clone();
            }
        }
        // Unknown — suppress error when we have an extends class (GDScript is dynamic)
        if self.extends.is_none() {
            self.diagnostics.push(Diagnostic::error(
                format!("Unknown name: {name}"),
                span.clone(),
            ));
        }
        InferredType::Variant
    }

    fn lookup_attr(&mut self, obj_ty: &InferredType, attr: &str, span: &Span) -> InferredType {
        // Unwrap Optional so that attribute access on a narrowed (or un-guarded) optional
        // still resolves rather than falling through to Variant.
        let effective_ty = match obj_ty {
            InferredType::Optional(inner) => inner.as_ref(),
            other => other,
        };
        // Vector/Color component fields → Float (f32 in godot-rust)
        match (effective_ty, attr) {
            (InferredType::Vector2 | InferredType::Vector2i, "x" | "y") |
            (InferredType::Vector3 | InferredType::Vector3i, "x" | "y" | "z") |
            (InferredType::Vector4 | InferredType::Vector4i, "x" | "y" | "z" | "w") |
            (InferredType::Color, "r" | "g" | "b" | "a") => return InferredType::Float,
            _ => {}
        }
        if let InferredType::Class(class) = effective_ty {
            // User-defined enum access (e.g. State.WALKING) — type is UserEnum
            if self.local_enums.contains(class.as_str()) {
                return InferredType::UserEnum { name: class.clone() };
            }
            // Vector/Color class names used as values (e.g. from Vector3.ZERO attribute access)
            // also have float component fields
            if matches!(
                (class.as_str(), attr),
                ("Vector2" | "Vector2i", "x" | "y") |
                ("Vector3" | "Vector3i", "x" | "y" | "z") |
                ("Vector4" | "Vector4i", "x" | "y" | "z" | "w") |
                ("Color", "r" | "g" | "b" | "a")
            ) {
                return InferredType::Float;
            }
            // Static constants on vector/color types (ALL_CAPS) return the type itself
            // e.g. Vector3.ZERO, Vector3.ONE, Color.RED → InferredType::Vector3, InferredType::Color
            if matches!(class.as_str(), "Vector2" | "Vector2i" | "Vector3" | "Vector3i" | "Vector4" | "Vector4i" | "Color")
                && attr.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
            {
                if let Some(ty) = builtin_type(class) {
                    return ty;
                }
            }
            // Enum constants (e.g. DisplayServer.WINDOW_MODE_FULLSCREEN → Enum)
            if attr.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()) {
                if let Some((enum_name, _variant)) = self.registry.resolve_enum_constant(class, attr) {
                    return InferredType::Enum { class: Some(class.to_string()), name: enum_name };
                }
            }
            if let Some(prop) = self.registry.resolve_property(class, attr) {
                return prop.ty.clone();
            }
            self.diagnostics.push(Diagnostic::warning(
                format!("Unknown member: {attr}"),
                span.clone(),
            ));
        }
        InferredType::Variant
    }

    /// Resolve the return type of a method call on a receiver whose type is known.
    /// Walks the inheritance chain via the registry; returns Variant if not found.
    fn resolve_method_return(&self, obj_ty: &InferredType, method_name: &str) -> InferredType {
        let class = match obj_ty {
            InferredType::Class(c) => c.as_str(),
            InferredType::Optional(inner) => {
                if let InferredType::Class(c) = inner.as_ref() { c.as_str() } else { return InferredType::Variant; }
            }
            _ => return InferredType::Variant,
        };
        self.registry.resolve_method(class, method_name)
            .map(|m| m.return_type.clone())
            .unwrap_or(InferredType::Variant)
    }

    fn subscript_elem_type(&self, ty: &InferredType) -> InferredType {
        match ty {
            InferredType::TypedArray(elem) => *elem.clone(),
            InferredType::UntypedArray | InferredType::Dictionary => InferredType::Variant,
            InferredType::PackedByteArray
            | InferredType::PackedInt32Array
            | InferredType::PackedInt64Array => InferredType::Int,
            InferredType::PackedFloat32Array
            | InferredType::PackedFloat64Array => InferredType::Float,
            InferredType::PackedStringArray => InferredType::GdString,
            InferredType::PackedVector2Array => InferredType::Vector2,
            InferredType::PackedVector3Array => InferredType::Vector3,
            InferredType::PackedColorArray => InferredType::Color,
            _ => InferredType::Variant,
        }
    }

    fn infer_unaryop(&mut self, op: &UnaryOp, operand: &InferredType, span: &Span) -> InferredType {
        match op {
            UnaryOp::Not => InferredType::Bool,
            UnaryOp::BitNot => InferredType::Int,
            UnaryOp::Neg => match operand {
                InferredType::Int   => InferredType::Int,
                InferredType::Float => InferredType::Float,
                _ => {
                    self.diagnostics.push(Diagnostic::warning(
                        "Negation of non-numeric type, widening to Variant".to_string(),
                        span.clone(),
                    ));
                    InferredType::Variant
                }
            },
        }
    }

    // ── Scope helpers ─────────────────────────────────────────────────────────

    fn set_local(&mut self, name: String, ty: InferredType) {
        if let Some(scope) = self.local_scopes.last_mut() {
            scope.insert(name, ty);
        }
    }
}

// ── Pure helpers (no &mut self needed) ───────────────────────────────────────

fn infer_binop(lhs: &InferredType, op: &BinOp, rhs: &InferredType) -> InferredType {
    match op {
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge
        | BinOp::And | BinOp::Or
        | BinOp::Is | BinOp::IsNot | BinOp::In | BinOp::NotIn => InferredType::Bool,

        BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => InferredType::Int,

        BinOp::As => rhs.clone(),

        BinOp::Mod => {
            if lhs == &InferredType::GdString {
                InferredType::GdString
            } else {
                numeric_promote(lhs, rhs)
            }
        }
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow => {
            numeric_promote(lhs, rhs)
        }
    }
}

fn numeric_promote(lhs: &InferredType, rhs: &InferredType) -> InferredType {
    match (lhs, rhs) {
        (InferredType::Float, _) | (_, InferredType::Float) => InferredType::Float,
        (InferredType::Int, InferredType::Int) => InferredType::Int,
        (InferredType::GdString, InferredType::GdString) => InferredType::GdString,
        _ if lhs == rhs => lhs.clone(),
        _ => InferredType::Variant,
    }
}

/// Map a GDScript built-in type name to `InferredType`. Returns `None` for unknown names.
fn builtin_type(name: &str) -> Option<InferredType> {
    Some(match name {
        "int"               => InferredType::Int,
        "float"             => InferredType::Float,
        "bool"              => InferredType::Bool,
        "String"            => InferredType::GdString,
        "StringName"        => InferredType::StringName,
        "NodePath"          => InferredType::NodePath,
        "Vector2"           => InferredType::Vector2,
        "Vector2i"          => InferredType::Vector2i,
        "Vector3"           => InferredType::Vector3,
        "Vector3i"          => InferredType::Vector3i,
        "Vector4"           => InferredType::Vector4,
        "Vector4i"          => InferredType::Vector4i,
        "Color"             => InferredType::Color,
        "Rect2"             => InferredType::Rect2,
        "Rect2i"            => InferredType::Rect2i,
        "Transform2D"       => InferredType::Transform2D,
        "Transform3D"       => InferredType::Transform3D,
        "Basis"             => InferredType::Basis,
        "Quaternion"        => InferredType::Quaternion,
        "Plane"             => InferredType::Plane,
        "AABB"              => InferredType::Aabb,
        "Projection"        => InferredType::Projection,
        "Array"             => InferredType::UntypedArray,
        "Dictionary"        => InferredType::Dictionary,
        "PackedByteArray"   => InferredType::PackedByteArray,
        "PackedInt32Array"  => InferredType::PackedInt32Array,
        "PackedInt64Array"  => InferredType::PackedInt64Array,
        "PackedFloat32Array"  => InferredType::PackedFloat32Array,
        "PackedFloat64Array"  => InferredType::PackedFloat64Array,
        "PackedStringArray"   => InferredType::PackedStringArray,
        "PackedVector2Array"  => InferredType::PackedVector2Array,
        "PackedVector3Array"  => InferredType::PackedVector3Array,
        "PackedColorArray"    => InferredType::PackedColorArray,
        "Rid"       => InferredType::Rid,
        "Callable"  => InferredType::Callable,
        "Signal"    => InferredType::Signal,
        "Variant"   => InferredType::Variant,
        "void"      => InferredType::Void,
        _ => return None,
    })
}

fn is_builtin(name: &str) -> bool {
    matches!(name,
        "print" | "printerr" | "push_error" | "push_warning"
        | "len" | "range"
        | "abs" | "min" | "max" | "clamp"
        | "floor" | "ceil" | "round" | "sqrt" | "pow"
        | "sin" | "cos" | "tan" | "atan2"
        | "asin" | "acos" | "atan"
        | "deg_to_rad" | "rad_to_deg"
        | "sign" | "is_nan" | "lerp" | "snapped" | "wrapi" | "wrapf"
        | "str" | "int" | "float" | "typeof" | "is_instance_valid"
        | "randi" | "randf" | "randi_range" | "randf_range" | "seed"
        | "log" | "exp" | "is_inf"
        | "fmod" | "fposmod"
        | "inverse_lerp" | "is_equal_approx" | "is_zero_approx"
        | "smoothstep" | "ease"
        | "nearest_po2" | "hash"
        | "var_to_str" | "str_to_var"
        | "posmod"
        | "move_toward" | "pingpong"
        | "cubic_interpolate" | "bezier_interpolate"
        | "db_to_linear" | "linear_to_db"
        | "print_verbose"
    )
}

fn builtin_ret(name: &str, arg_types: &[InferredType]) -> InferredType {
    match name {
        "print" | "printerr" | "push_error" | "push_warning" | "seed" => InferredType::Void,
        "len" | "wrapi" | "randi" | "randi_range" => InferredType::Int,
        "randf" | "randf_range" | "deg_to_rad" | "rad_to_deg" | "wrapf"
        | "floor" | "ceil" | "round" | "sqrt" | "atan2" | "lerp" | "snapped" => InferredType::Float,
        "sin" | "cos" | "tan" => InferredType::Float,
        "str" => InferredType::GdString,
        "int" => InferredType::Int,
        "float" => InferredType::Float,
        "typeof" => InferredType::Int,
        "is_instance_valid" | "is_nan" => InferredType::Bool,
        "pow" => InferredType::Float,
        "range" => InferredType::TypedArray(Box::new(InferredType::Int)),
        "abs" | "sign" | "min" | "max" | "clamp" =>
            arg_types.first().cloned().unwrap_or(InferredType::Variant),
        "asin" | "acos" | "atan"
        | "log" | "exp"
        | "fmod" | "fposmod"
        | "inverse_lerp" => InferredType::Float,
        "is_inf" | "is_equal_approx" | "is_zero_approx" => InferredType::Bool,
        "smoothstep" | "ease" => InferredType::Float,
        "nearest_po2" | "hash" => InferredType::Int,
        "var_to_str" => InferredType::GdString,
        "posmod" => InferredType::Int,
        "move_toward" | "pingpong"
        | "cubic_interpolate" | "bezier_interpolate"
        | "db_to_linear" | "linear_to_db" => InferredType::Float,
        "print_verbose" => InferredType::Void,
        _ => InferredType::Variant,
    }
}
