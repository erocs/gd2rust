# gd2rust — Architecture

## Pipeline Stages

```
╔══════════════════════════════════════════════════════════════════╗
║                         FRONTEND                                 ║
║                                                                  ║
║   ┌─────────────────────────────┐                                ║
║   │     Class Registry Build     │  ← pre-pass (all files)      ║
║   └──────────────┬──────────────┘                                ║
║                  │ ClassRegistry                                  ║
║   ┌──────────────▼──────────────────────────────┐               ║
║   │             Per-file pipeline                              │               ║
║   │   Lexer → Parser → AST → Type Inferrer (+ SceneMap opt.)  │               ║
║   └──────────────┬──────────────────────────────┘               ║
╚══════════════════╪═══════════════════════════════════════════════╝
                   │ Typed AST  (is_virtual resolved, TypeEnv)
╔══════════════════╪═══════════════════════════════════════════════╗
║                  │          BACKEND                              ║
║                  │                                               ║
║            ┌─────▼──────┐   ┌─────────┐                         ║
║            │  TypeMap   │   │  ApiMap │  (swappable per target) ║
║            └─────┬──────┘   └────┬────┘                         ║
║                  └──────┬────────┘                               ║
║                         ▼                                        ║
║                  Code Generator  →  Project Emitter              ║
╚══════════════════════════════════════════════════════════════════╝
```

Each stage is a discrete Rust module with a well-defined input/output contract. Stages
communicate only through their typed output — no shared mutable state between stages.

### Frontend / Backend Split

The frontend (Class Registry, Lexer, Parser, AST, Type Inferrer) knows only about
GDScript. It is output-language agnostic. The backend (TypeMap, ApiMap, Code Generator,
Project Emitter) knows only about the target language and build system.

The contract between them is the **Typed AST + TypeEnv** — specifically, a fully annotated
AST where every `Func` node already carries `is_virtual` and `virtual_trait` metadata
resolved by the Type Inferrer. The backend never needs to re-query the ClassRegistry for
structural decisions; all frontend-derivable facts are baked into the AST before the
backend sees it.

The backend has four components, each independently swappable:

| Component | Responsibility | Swapped for new target? |
|-----------|---------------|------------------------|
| `TypeMap` | Primitive/class type name translation (`int`→`i64` etc.) | Yes — full replacement |
| `ApiMap` | Built-in call translation (`print`→`godot_print!` etc.) | Yes — full replacement |
| `Code Generator` | Structural source emission (classes, methods, control flow) | Yes — full replacement |
| `Project Emitter` | File/project layout on disk | Yes — full replacement |

The current backend targets Rust + `gdext`. Future backends (e.g. WASM build configuration,
C#) implement all four components and plug in at this boundary without touching the frontend.
See `docs/roadmap.md` for tracked stretch goals.

### Pipeline Phases

The pipeline runs in two top-level phases:

1. **Class Registry Build** — a pre-pass that scans *all* input `.gd` files before any
   transpilation begins, building a complete `ClassRegistry` of every user-defined and
   built-in class. This must complete before per-file transpilation starts.
2. **Per-file pipeline** — each `.gd` file is lexed, parsed, type-inferred, and code-
   generated independently, with the `ClassRegistry` available as a read-only input.

---

## 0. Class Registry Builder (`class_registry/`)

**Input:** All `.gd` file paths in the project + `extension_api.json` (primary Godot DB) + optional
third-party plugin `extension_api.json` supplements
**Output:** `ClassRegistry` (read-only, shared across all per-file pipeline runs)

This pre-pass runs before any file is lexed. It builds a unified lookup table of every
class the type inferrer and code generator may encounter.

### What the ClassRegistry Contains

| Entry | Source | Contents |
|-------|--------|----------|
| Built-in Godot classes | `extension_api.json` (bundled) | Class name, parent class, all properties (name + type), all methods (params + return type + whether virtual), all signals |
| User-defined classes | Shallow parse of each input `.gd` | `class_name`, `extends` target, all `var` and `func` signatures, inner `class` blocks |
| Third-party GDExtension classes | User-supplied `extension_api.json` | Same fields as built-in, sourced from plugin's exported API |
| Inner classes | Shallow parse of each input `.gd` | Registered under `OuterClass.InnerClass` qualified name |

### Why a Separate Pre-Pass?

Without this pre-pass, the type inferrer for `player.gd` would have no way to resolve
`extends Enemy` if `enemy.gd` hasn't been processed yet. Processing order would become
load-bearing, and circular references between user classes would be unresolvable. The
pre-pass eliminates both problems by making all declarations visible before inference
begins on any file.

### Shallow Parse

The pre-pass does **not** run the full parser. It uses a lightweight scanner that only
extracts top-level declarations (`class_name`, `extends`, `var`, `const`, `func`,
`signal`, `class`) and their type annotations. Function bodies are skipped entirely.
This keeps the pre-pass fast even for large projects.

### Class Hierarchy and Virtual Method Resolution

For each class in the registry the builder also resolves:

- The full **inheritance chain** (e.g. `Player → CharacterBody2D → PhysicsBody2D → …`)
- The **virtual method trait name** for `gdext`: the `I` prefix + class name
  (`CharacterBody2D` → `ICharacterBody2D`). This is a mechanical derivation from the
  class name, but the registry confirms the class is real before the code generator emits
  the trait impl.
- Which methods anywhere in the inheritance chain are **virtual** (sourced from the class
  DB `is_virtual` flag), so the code generator knows whether a method override goes in
  `impl IFoo for Bar` or `#[godot_api] impl Bar`.

### Fallback Behavior

| Situation | Registry Entry | Diagnostic |
|-----------|---------------|-----------|
| `extends UnknownClass` | Recorded as `Unknown`; base type becomes `Object` | Error |
| Third-party class, no supplement supplied | `Unknown` | Warning; suggest `--extension-api` flag |
| Inner class referenced before outer class is scanned | Deferred; resolved in second registry pass | None |

### Error Handling
- `RegistryError` for unresolvable `extends` targets; these are errors (not warnings)
  because an incorrect base type produces uncompilable Rust
- All other unknowns are warnings; transpilation continues with `Gd<Object>` fallback

---

## 1. Lexer (`lexer/`)

**Input:** Raw `&str` of GDScript source
**Output:** `Vec<Token>` (with span information)

GDScript is indentation-sensitive like Python. The lexer inserts synthetic `INDENT` and
`DEDENT` tokens whenever the indentation level increases or decreases. This simplifies the
parser, which never needs to inspect whitespace directly.

### Responsibilities
- Produce tokens for all GDScript keywords (`func`, `var`, `class`, `extends`, `signal`,
  `await`, `match`, `for`, `while`, `if`, `elif`, `else`, `return`, `pass`, `self`,
  `super`, `static`, `const`, `enum`)
- Handle annotations: `@export`, `@tool`, `@onready`, `@export_range`, etc.
- Handle string literals (single/double quote, multiline `"""`)
- Track line/column for error reporting
- Emit `INDENT` / `DEDENT` based on leading-whitespace changes
- Emit `NEWLINE` (logical line end) vs `NL` (continuation or blank line)

### Error Handling
- `LexError` with span and message; lexing continues (error-recovery mode) to report
  multiple errors in a single pass

---

## 2. Parser (`parser/`)

**Input:** `&[Token]`
**Output:** `ast::File` (root AST node)

A hand-written recursive-descent parser. GDScript's grammar is unambiguous with one token
of lookahead in most cases; a small set of productions need two tokens.

### Responsibilities
- Consume `INDENT`/`DEDENT` to build block structure
- Produce an untyped AST — type annotations present in the source are stored as
  `Option<TypeExpr>` on the relevant nodes, but no inference is done here
- Parse all top-level constructs: `class_name`, `extends`, `const`, `var`, `func`,
  `signal`, `enum`, `class` (inner class)
- Parse expressions: binary ops, unary ops, subscript, attribute access, function call,
  `await`, ternary (`x if cond else y`), lambda, array/dict literals
- Parse statements: `if/elif/else`, `for`, `while`, `match`, `return`, `pass`,
  `break`, `continue`, assignment (simple and augmented `+=`, `-=`, …)

### Error Handling
- `ParseError` with span and expected-vs-got message
- Panic-mode recovery: skip to next `NEWLINE` or `DEDENT` and continue

---

## 3. AST (`ast/`)

**Input/Output:** shared data structures used by all later stages

The AST is a tree of `enum` and `struct` types. Every node carries a `Span` for error
reporting and an `Option<InferredType>` slot that starts `None` and is filled by the
Type Inferrer.

### Key Node Types

| Node | Fields |
|------|--------|
| `File` | `class_name`, `extends`, items: `Vec<Item>` |
| `Item` | `ClassVar`, `Func`, `Signal`, `Enum`, `Const`, `InnerClass` |
| `ClassVar` | `name`, `type_hint`, `default_value`, `annotations` |
| `Func` | `name`, `params`, `return_type`, `body: Vec<Stmt>`, `is_static`, `is_virtual: bool`, `virtual_trait: Option<String>` |
| `Signal` | `name`, `params` |
| `Stmt` | `If`, `For`, `While`, `Match`, `Return`, `Assign`, `AugAssign`, `Expr`, `Pass`, `Break`, `Continue`, `VarDecl` |
| `Expr` | `Literal`, `Name`, `Attribute`, `Subscript`, `Call`, `BinOp`, `UnaryOp`, `Await`, `Ternary`, `Lambda`, `Array`, `Dict` |
| `TypeExpr` | `Named(String)`, `Parameterized(String, Vec<TypeExpr>)` — e.g. `Array[int]` |

---

## 4. Type Inferrer (`type_inferrer/`)

**Input:** `ast::File` (with empty `InferredType` slots) + `ClassRegistry` + optional `SceneMap`
**Output:** `ast::File` (with filled `InferredType` slots) + `TypeEnv`

The type inferrer performs a two-pass analysis within a single file:

1. **Declaration pass** — register all top-level class vars, function signatures, signals,
   and inner classes into the file-local `TypeEnv`
2. **Inference pass** — walk each function body, propagating types through assignments and
   expressions; resolve cross-class references via the `ClassRegistry`

### Responsibilities
- Infer types for `var x := expr` (walrus-style local variables)
- Resolve `self.field` and `super.method()` using the file-local `TypeEnv`
- Resolve cross-class attribute access (e.g., `enemy.health`) by looking up the field
  in the `ClassRegistry` entry for `Enemy`
- Validate that `extends T` names a class present in the `ClassRegistry`; emit an error
  if not
- **Annotate each `Func` node** with `is_virtual` and `virtual_trait` by querying the
  ClassRegistry inheritance chain — this is frontend knowledge (derived purely from
  GDScript structure) and must not be re-derived in the backend
- Resolve `$Path`, `%Name`, and explicit `get_node(^"path")` calls to their exact
  Godot class using the optional `SceneMap`; falls back to last-segment heuristic
  (e.g. `$DirectionalLight3D` → `Class("DirectionalLight3D")`) then `Class("Node")`
- Fall back to `Variant` with a warning when a type cannot be resolved
- Detect cycles in type dependencies (e.g., mutually recursive inference)

> **Note on type mapping:** The Type Inferrer records a backend-agnostic `InferredType`
> enum on each node (`InferredType::Int`, `InferredType::Float`, `InferredType::Class(name)`
> etc.). Translation to a concrete target-language type string (`i64`, `double`, `Foo`) is
> performed by the backend's `TypeMap` — not here. This keeps the inferrer output
> language-neutral.

### Error Handling
- `TypeError` with span, description, and a suggested fix when available
- Warnings (not errors) for `Variant` fallbacks — the code is still emittable

---

## 5. Backend: `TypeMap` + `ApiMap` + Code Generator (`codegen/`)

These three components are treated as a unit — they are always replaced together when
targeting a new output language. They share no state with the frontend.

### 5a. `TypeMap` (trait)

**Input:** `InferredType` (backend-agnostic enum from the Type Inferrer)
**Output:** `String` (target-language type name)

```
trait TypeMap {
    fn map_primitive(&self, ty: InferredType) -> String;
    fn map_class(&self, name: &str) -> String;
    fn map_array(&self, elem_type: &str) -> String;
    fn map_optional(&self, inner_type: &str) -> String;
}
```

The Rust implementation maps `InferredType::Int` → `"i64"`, `InferredType::Class("Node2D")`
→ `"Gd<Node2D>"`, etc. A C# implementation would map the same inputs to `"long"`, `"Node2D"`,
etc.

### 5b. `ApiMap` (trait)

**Input:** A GDScript built-in call expression (callee name + argument types)
**Output:** `String` (target-language call expression)

```
trait ApiMap {
    fn map_call(&self, callee: &str, args: &[InferredType]) -> Option<String>;
}
```

`map_call` returns `None` for calls that are not built-ins; the Code Generator then emits
a regular method call. The Rust implementation handles `print` → `godot_print!(…)`,
`Input.get_axis` → `Input::singleton().get_axis(…)`, etc. This table is large and entirely
backend-specific — isolating it here makes it independently testable and trivially
replaceable.

### 5c. Code Generator (`codegen/`)

**Input:** Typed `ast::File` + `TypeEnv` + `TypeMap` + `ApiMap`
**Output:** `GeneratedSource` (source text) per class

The code generator traverses the typed AST and emits target-language source. It uses a
simple indented-string builder for readability of the output. It does **not** consult the
ClassRegistry — all structural decisions (is this method virtual? what is the base class?)
are already resolved on the AST nodes by the Type Inferrer.

#### Responsibilities
- Emit the class declaration using type names from `TypeMap`
- Read `func.is_virtual` and `func.virtual_trait` to route each method to the correct
  impl block — no ClassRegistry lookup required
- Emit non-virtual public methods in the exported API block
- Translate GDScript operators and control flow to target-language equivalents
- Delegate all built-in call translation to `ApiMap.map_call()`
- Emit necessary imports/`use` statements
- Does **not** pretty-print — output is piped through the target formatter
  (e.g. `rustfmt` for Rust, `dotnet format` for C#) after generation

---

## 6. Project Emitter (`emitter/`)

**Input:** `Vec<(ClassName, GeneratedSource)>` + project metadata
**Output:** Directory tree written to disk

`GeneratedSource` is a plain string of target-language source text. The emitter treats it
as opaque — it does not parse or inspect the source, only write it to the correct path.

### Responsibilities
- Determine the output file path for each class (convention may differ per target language)
- Write each class's source to disk
- Write any project/build system files required by the target (e.g. `Cargo.toml`,
  `.gdextension` manifest for Rust; `.csproj` for C#)
- Optionally invoke the target formatter on all generated files

### Platform Targets

The emitter is the only stage coupled to the build target. All frontend stages and the
Code Generator are platform-agnostic. The current emitter targets native Rust + `gdext`
(`.dll` / `.so` / `.dylib`). See `docs/roadmap.md` for WASM and alternate language backend
stretch goals.

---

## Cross-Cutting Concerns

### Diagnostics
All stages emit diagnostics into a shared `DiagnosticBag`. After the full pipeline runs,
diagnostics are printed and the process exits non-zero if any errors are present.

### Spans
Every AST node carries a `Span { file: PathBuf, line: u32, col: u32, len: u32 }`. Error
messages include the span so editors can navigate directly to the problem.

### Godot Class DB and ClassRegistry

The `ClassRegistry` is the single source of truth for class knowledge across the entire
frontend. It is built once during the pre-pass (stage 0) and passed as a read-only
reference to the Type Inferrer (stage 4). The backend (stages 5–6) does not receive the
ClassRegistry — all facts it needs are already encoded on the Typed AST by the time the
frontend hands off.

**Sources loaded into the registry:**

| Source | CLI flag | Notes |
|--------|----------|-------|
| Bundled `extension_api.json` | (always loaded) | Generated from `godot --dump-extension-api` for Godot 4.6.1; versioned with the tool |
| User-supplied DB override | `--godot-api <path>` | Replace the bundled DB; use when targeting a custom Godot build or a different Godot version |
| Third-party plugin supplement | `--extension-api <path>` | Additive; merged on top of the primary DB; can be specified multiple times |
| User `.gd` source files | (always scanned) | Shallow-parsed; provides all user-defined class declarations |

The bundled DB is regenerated and committed whenever the tool's minimum supported Godot
version changes. The version it was generated from is recorded in the DB's `header` field
and printed in `gd2rust --version` output so mismatches are detectable.

### Keeping in Sync with Godot and gdext

Two artifacts must stay aligned with the project's Godot version:

1. **`extension_api.json`** — regenerate with `godot --dump-extension-api` whenever
   upgrading Godot. The current bundled DB targets **Godot 4.6.1**.
2. **`gdext` version pin in emitted `Cargo.toml`** — `gdext` publishes releases tied to
   specific Godot versions. Use the `gdext` release tested against Godot 4.6.x. Check the
   [gdext compatibility matrix](https://github.com/godot-rust/gdext) before bumping either.

If these two fall out of sync — e.g., the bundled DB is from 4.6.1 but the emitted crate
pins a `gdext` built for 4.4 — generated code may reference API that `gdext` doesn't
expose yet, or miss virtual methods added in the newer Godot version. The tool emits a
warning at startup if the DB header version and the known `gdext` target version differ.
