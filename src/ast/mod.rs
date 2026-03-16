//! Abstract Syntax Tree node types produced by the parser and annotated by the inferrer.
//!
//! See `docs/api/ast.md` for the full API specification.
//!
//! Every node carries a `Span`. Every expression carries an `inferred_type` slot
//! (`None` after parsing; `Some(_)` after the Type Inferrer runs).
//!
//! # Root
//! - [`File`] — `{ span, class_name, extends, items: Vec<Item> }`
//!
//! # Top-level items ([`Item`] enum)
//! - [`ClassVar`] — `{ name, type_hint, default_value, annotations, inferred_type }`
//! - [`Func`] — `{ name, params, return_type, body, is_static, is_coroutine,`
//!              `  is_virtual, virtual_trait, inferred_return_type }`
//!   - `is_coroutine` — set by parser (syntactic; true if any `Await` in body)
//!   - `is_virtual` / `virtual_trait` — set by Type Inferrer
//! - [`Param`] — `{ name, type_hint, default_value, inferred_type }`
//! - [`Signal`] — `{ name, params }`
//! - [`GdEnum`] — `{ name, variants: Vec<EnumVariant> }` (`explicit_value: Option<i64>`)
//! - [`Const`] — `{ name, type_hint, value, inferred_type }`
//! - [`InnerClass`] — `{ name, extends, items: Vec<Item> }`
//!
//! `Item` provides `span()`, `as_func()`, `as_class_var()`, `as_signal()`,
//! `as_enum()`, `as_const()`, `as_inner_class()` helper methods.
//!
//! # Type expressions ([`TypeExpr`])
//! - `Named(Spanned<String>)` — `int`, `Node2D`, `MyClass`
//! - `Parameterized(Spanned<String>, Vec<TypeExpr>)` — `Array[int]`
//!
//! # Annotations ([`Annotation`])
//! `Export`, `ExportRange { min, max, step }`, `ExportEnum { variants }`,
//! `Tool`, `OnReady`, `WarningIgnore(String)`, `Unknown { name, args }` (forward compat)
//!
//! # Statements ([`Stmt`] / [`StmtKind`])
//! `If(IfStmt)`, `For(ForStmt)`, `While(WhileStmt)`, `Match(MatchStmt)`,
//! `Return(Option<Expr>)`, `Assign(AssignStmt)`, `AugAssign(AugAssignStmt)`,
//! `VarDecl(VarDecl)`, `ExprStmt(Expr)`, `Pass`, `Break`, `Continue`
//!
//! ## Control flow detail
//! - [`IfStmt`] — `condition`, `then_body`, `elif_branches: Vec<ElifBranch>`, `else_body`
//! - [`ForStmt`] — `variable`, `type_hint`, `iterable`, `body`
//! - [`WhileStmt`] — `condition`, `body`
//! - [`MatchStmt`] — `value`, `arms: Vec<MatchArm>`
//! - [`MatchPattern`] — `Wildcard | Literal | Binding { name, inferred_type } | EnumVariant { enum_name, variant } | Array | Rest | Alternative`
//! - [`VarDecl`] — `name`, `type_hint`, `initializer`, `is_inferred` (`:=`), `inferred_type`
//! - [`AugAssignOp`] — `Add Sub Mul Div Mod BitAnd BitOr BitXor Shl Shr`
//!
//! # Expressions ([`Expr`] / [`ExprKind`])
//! - Literals: `IntLit`, `FloatLit`, `StringLit`, `BoolLit`, `Null`
//! - Names: `Name(String)`, `SelfExpr`, `SuperExpr`
//! - Access: `Attribute(Box<Expr>, Spanned<String>)`, `Subscript(Box<Expr>, Box<Expr>)`
//! - Calls: `Call { callee, args, kwargs }`
//! - Operators: `BinOp(Box<Expr>, BinOp, Box<Expr>)`, `UnaryOp(UnaryOp, Box<Expr>)`
//! - GDScript-specific: `Await(Box<Expr>)`, `Ternary { condition, then_expr, else_expr }`,
//!   `Lambda { params, body: Vec<Stmt>, is_coroutine }`
//! - Compound literals: `Array(Vec<Expr>)`, `Dict(Vec<(Expr, Expr)>)`
//! - Node shorthands: `GetNode(Spanned<String>)` (`$Path`), `UniqueNode(Spanned<String>)` (`%Name`)
//!
//! ## Operators
//! - [`BinOp`]: `Add Sub Mul Div Mod Pow Eq Ne Lt Gt Le Ge And Or BitAnd BitOr BitXor Shl Shr Is IsNot In NotIn As`
//! - [`UnaryOp`]: `Neg Not BitNot`

#[cfg(test)]
mod tests;
