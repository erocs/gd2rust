# API: AST (`ast`)

All node types produced by the parser and annotated by the type inferrer. The parser
fills structural fields; the type inferrer fills `inferred_*` fields (which start `None`).

Every node carries a `Span`. Every expression carries an `inferred_type` slot.

---

## Root

### `File`

The root node for one `.gd` file.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct File {
    pub span: Span,
    pub class_name: Option<Spanned<String>>,
    pub extends: Option<Spanned<String>>,
    pub items: Vec<Item>,
}
```

---

## Top-Level Items

### `Item`

```rust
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
    pub fn span(&self) -> &Span;
    pub fn as_func(&self) -> Option<&Func>;
    pub fn as_class_var(&self) -> Option<&ClassVar>;
    pub fn as_signal(&self) -> Option<&Signal>;
    pub fn as_enum(&self) -> Option<&GdEnum>;
    pub fn as_const(&self) -> Option<&Const>;
    pub fn as_inner_class(&self) -> Option<&InnerClass>;
}
```

### `ClassVar`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct ClassVar {
    pub span: Span,
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub default_value: Option<Expr>,
    pub annotations: Vec<Annotation>,
    /// Filled by Type Inferrer.
    pub inferred_type: Option<InferredType>,
}
```

### `Func`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    pub span: Span,
    pub name: Spanned<String>,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub body: Vec<Stmt>,
    pub is_static: bool,
    /// Filled by Parser: true if any Await expression appears anywhere in the body.
    /// Determined syntactically — no type information needed.
    pub is_coroutine: bool,
    /// Filled by Type Inferrer: true if this method is virtual in the base class.
    pub is_virtual: bool,
    /// Filled by Type Inferrer: the gdext trait name to implement, if virtual.
    /// e.g. "ICharacterBody2D"
    pub virtual_trait: Option<String>,
    /// Filled by Type Inferrer.
    pub inferred_return_type: Option<InferredType>,
}
```

### `Param`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub span: Span,
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub default_value: Option<Expr>,
    /// Filled by Type Inferrer.
    pub inferred_type: Option<InferredType>,
}
```

### `Signal`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Signal {
    pub span: Span,
    pub name: Spanned<String>,
    pub params: Vec<Param>,
}
```

### `GdEnum`

```rust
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
    /// If None, value is auto-assigned (0, 1, 2, …).
    pub explicit_value: Option<i64>,
}
```

### `Const`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Const {
    pub span: Span,
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub value: Expr,
    /// Filled by Type Inferrer.
    pub inferred_type: Option<InferredType>,
}
```

### `InnerClass`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct InnerClass {
    pub span: Span,
    pub name: Spanned<String>,
    pub extends: Option<Spanned<String>>,
    pub items: Vec<Item>,
}
```

---

## Type Expressions

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum TypeExpr {
    /// A simple named type: `int`, `Node2D`, `MyClass`
    Named(Spanned<String>),
    /// A parameterized type: `Array[int]`, `Dictionary`
    Parameterized(Spanned<String>, Vec<TypeExpr>),
}

impl TypeExpr {
    pub fn span(&self) -> &Span;
    pub fn name(&self) -> &str;
}
```

---

## Annotations

```rust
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
    Tool,
    OnReady,
    WarningIgnore(String),
    /// Any annotation not explicitly recognized — stored for forward compatibility.
    Unknown {
        name: String,
        args: Vec<String>,
    },
}
```

---

## Statements

### `Stmt`

```rust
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
    Pass,
    Break,
    Continue,
}
```

### `IfStmt`

```rust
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
```

### `ForStmt`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct ForStmt {
    pub variable: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    pub iterable: Expr,
    pub body: Vec<Stmt>,
}
```

### `WhileStmt`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct WhileStmt {
    pub condition: Expr,
    pub body: Vec<Stmt>,
}
```

### `MatchStmt`

```rust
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
    Wildcard,                         // _
    Literal(Expr),                    // 1, "foo", true
    /// A binding pattern introduces a new variable scoped to the arm body.
    /// `inferred_type` is filled by the Type Inferrer from the matched value's type.
    Binding {
        name: Spanned<String>,
        inferred_type: Option<InferredType>,
    },
    /// A qualified enum variant pattern. Stores each component separately
    /// so downstream stages can extract the enum type name and variant name
    /// without splitting on `.`.
    EnumVariant {
        enum_name: Spanned<String>,
        variant: Spanned<String>,
    },                                // MyEnum.VALUE
    Array(Vec<MatchPattern>),         // [a, b, _]
    /// Rest / spread pattern inside an array pattern. Matches zero or more
    /// remaining elements. Corresponds to the `..` token in GDScript 4.
    Rest,                             // ..
    Alternative(Vec<MatchPattern>),   // 1, 2, 3
}
```

### `AssignStmt`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct AssignStmt {
    pub target: Expr,
    pub value: Expr,
}
```

### `AugAssignStmt`

```rust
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
```

### `VarDecl`

Local variable declaration inside a function body.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    pub name: Spanned<String>,
    pub type_hint: Option<TypeExpr>,
    /// The right-hand side expression. None for `var x: Type` with no default.
    /// Always Some for the `:=` inferred form.
    pub initializer: Option<Expr>,
    /// Invariant: `is_inferred == true` implies `initializer.is_some()`.
    /// The `:=` form always requires a right-hand side expression.
    pub is_inferred: bool,      // true if declared with :=
    /// Filled by Type Inferrer.
    pub inferred_type: Option<InferredType>,
}
```

---

## Expressions

### `Expr`

Expressions carry both a span and a type slot so the backend never needs to re-derive
source location or type.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub span: Span,
    /// Filled by Type Inferrer.
    pub inferred_type: Option<InferredType>,
    pub kind: ExprKind,
}
```

### `ExprKind`

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    // Literals
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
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
        /// Full statement body (mirrors `Func.body`).
        /// Supports `return`, `var`, loops, and all other statements.
        body: Vec<Stmt>,
        /// Filled by Parser: true if any `Await` expression appears anywhere
        /// in this lambda's body (same scoping rule as `Func.is_coroutine`).
        is_coroutine: bool,
    },

    // Compound literals
    Array(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),

    // Node shorthands
    GetNode(Spanned<String>),       // $NodePath
    UniqueNode(Spanned<String>),    // %UniqueName
}
```

### `BinOp`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod, Pow,
    Eq, Ne, Lt, Gt, Le, Ge,
    And, Or,
    BitAnd, BitOr, BitXor, Shl, Shr,
    Is, IsNot, In, NotIn, As,
}
```

### `UnaryOp`

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,    // -
    Not,    // not / !
    BitNot, // ~
}
```
