//! Abstract Syntax Tree node types produced by the parser and annotated by the inferrer.
//!
//! See `docs/api/ast.md` for the full API specification.

use crate::shared::{Span, Spanned, InferredType};

#[cfg(test)]
mod tests;

// ── Root ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct File {
    pub span: Span,
    pub class_name: Option<Spanned<String>>,
    pub extends: Option<Spanned<String>>,
    pub items: Vec<Item>,
    pub is_tool: bool,
    pub is_abstract: bool,
    pub is_static_unload: bool,
}

// ── Top-Level Items ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    ClassVar(ClassVar),
    Func(Func),
    Signal(Signal),
    Enum(GdEnum),
    Const(Const),
    InnerClass(InnerClass),
}

impl Item {
    pub fn span(&self) -> &Span {
        match self {
            Item::ClassVar(v) => &v.span,
            Item::Func(f) => &f.span,
            Item::Signal(s) => &s.span,
            Item::Enum(e) => &e.span,
            Item::Const(c) => &c.span,
            Item::InnerClass(i) => &i.span,
        }
    }

    pub fn as_func(&self) -> Option<&Func> {
        if let Item::Func(f) = self { Some(f) } else { None }
    }

    pub fn as_class_var(&self) -> Option<&ClassVar> {
        if let Item::ClassVar(v) = self { Some(v) } else { None }
    }

    pub fn as_signal(&self) -> Option<&Signal> {
        if let Item::Signal(s) = self { Some(s) } else { None }
    }

    pub fn as_enum(&self) -> Option<&GdEnum> {
        if let Item::Enum(e) = self { Some(e) } else { None }
    }

    pub fn as_const(&self) -> Option<&Const> {
        if let Item::Const(c) = self { Some(c) } else { None }
    }

    pub fn as_inner_class(&self) -> Option<&InnerClass> {
        if let Item::InnerClass(i) = self { Some(i) } else { None }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassVar {
    pub span: Span,
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub default_value: Option<Expr>,
    pub annotations: Vec<Annotation>,
    pub inferred_type: Option<InferredType>,
    pub is_static: bool,
    pub getter: Option<Vec<Stmt>>,
    pub setter: Option<(String, Vec<Stmt>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    pub span: Span,
    pub name: Spanned<String>,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub body: Vec<Stmt>,
    pub is_static: bool,
    pub is_coroutine: bool,
    pub is_virtual: bool,
    pub virtual_trait: Option<String>,
    pub inferred_return_type: Option<InferredType>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub span: Span,
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub default_value: Option<Expr>,
    pub inferred_type: Option<InferredType>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Signal {
    pub span: Span,
    pub name: Spanned<String>,
    pub params: Vec<Param>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GdEnum {
    pub span: Span,
    pub name: Spanned<String>,
    pub variants: Vec<EnumVariant>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub span: Span,
    pub name: Spanned<String>,
    pub explicit_value: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Const {
    pub span: Span,
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub value: Expr,
    pub inferred_type: Option<InferredType>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InnerClass {
    pub span: Span,
    pub name: Spanned<String>,
    pub extends: Option<Spanned<String>>,
    pub items: Vec<Item>,
}

// ── Type Expressions ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum TypeExpr {
    Named(Spanned<String>),
    Parameterized(Spanned<String>, Vec<TypeExpr>),
}

impl TypeExpr {
    pub fn span(&self) -> &Span {
        match self {
            TypeExpr::Named(s) => &s.span,
            TypeExpr::Parameterized(s, _) => &s.span,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            TypeExpr::Named(s) => &s.value,
            TypeExpr::Parameterized(s, _) => &s.value,
        }
    }
}

// ── Annotations ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Annotation {
    Export,
    ExportRange {
        min: f64,
        max: f64,
        step: Option<f64>,
    },
    ExportEnum {
        variants: Vec<String>,
    },
    ExportGroup(String),
    ExportSubgroup(String),
    ExportFlags(Vec<String>),
    ExportMultiline,
    ExportPlaceholder(String),
    ExportFile,
    ExportDir,
    ExportGlobalFile,
    ExportGlobalDir,
    Tool,
    OnReady,
    Abstract,
    StaticUnload,
    WarningIgnore(String),
    Unknown {
        name: String,
        args: Vec<String>,
    },
}

// ── Statements ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub span: Span,
    pub kind: StmtKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    If(IfStmt),
    For(ForStmt),
    While(WhileStmt),
    Match(MatchStmt),
    Return(Option<Expr>),
    Assign(AssignStmt),
    AugAssign(AugAssignStmt),
    VarDecl(VarDecl),
    ExprStmt(Expr),
    Assert { condition: Expr, message: Option<Expr> },
    ChainedAssign { targets: Vec<Expr>, value: Expr },
    Breakpoint,
    Pass,
    Break,
    Continue,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfStmt {
    pub condition: Expr,
    pub then_body: Vec<Stmt>,
    pub elif_branches: Vec<ElifBranch>,
    pub else_body: Option<Vec<Stmt>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElifBranch {
    pub span: Span,
    pub condition: Expr,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForStmt {
    pub variable: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub iterable: Expr,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WhileStmt {
    pub condition: Expr,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchStmt {
    pub value: Expr,
    pub arms: Vec<MatchArm>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub span: Span,
    pub pattern: MatchPattern,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MatchPattern {
    Wildcard,
    Literal(Expr),
    Binding {
        name: Spanned<String>,
        inferred_type: Option<InferredType>,
    },
    EnumVariant {
        enum_name: Spanned<String>,
        variant: Spanned<String>,
    },
    Array(Vec<MatchPattern>),
    Rest,
    Alternative(Vec<MatchPattern>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssignStmt {
    pub target: Expr,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AugAssignStmt {
    pub target: Expr,
    pub op: AugAssignOp,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AugAssignOp {
    Add, Sub, Mul, Div, Mod,
    BitAnd, BitOr, BitXor,
    Shl, Shr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub initializer: Option<Expr>,
    pub is_inferred: bool,
    pub inferred_type: Option<InferredType>,
}

// ── Expressions ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub span: Span,
    pub inferred_type: Option<InferredType>,
    pub kind: ExprKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    // Literals
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    StringNameLit(String),
    NodePathLit(String),
    BoolLit(bool),
    Null,

    // Names
    Name(String),
    SelfExpr,
    SuperExpr,

    // Access
    Attribute(Box<Expr>, Spanned<String>),
    Subscript(Box<Expr>, Box<Expr>),

    // Calls
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
    },

    // Operators
    BinOp(Box<Expr>, BinOp, Box<Expr>),
    UnaryOp(UnaryOp, Box<Expr>),

    // GDScript-specific
    Await(Box<Expr>),
    Ternary {
        condition: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    Lambda {
        params: Vec<Param>,
        body: Vec<Stmt>,
        is_coroutine: bool,
    },

    // Compound literals
    Array(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),

    // Slice (array range)
    Slice {
        object: Box<Expr>,
        start: Option<Box<Expr>>,
        stop: Option<Box<Expr>>,
    },

    // Node shorthands
    GetNode(Spanned<String>),
    UniqueNode(Spanned<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod, Pow,
    Eq, Ne, Lt, Gt, Le, Ge,
    And, Or,
    BitAnd, BitOr, BitXor, Shl, Shr,
    Is, IsNot, In, NotIn, As,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
}
