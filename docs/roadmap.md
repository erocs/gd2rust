# gd2rust — Roadmap

Each phase delivers a working, tested increment of the transpiler. Phases are sequential:
a phase is considered complete when all its unit tests pass and the generated code
`cargo check`s cleanly against `gdext`.

---

## Phase 1 — Lexer + Parser (Core Subset)

**Goal:** Parse a meaningful subset of GDScript into an AST. No type inference or code
generation yet.

### Deliverables
- `lexer/` module: tokenizes GDScript; handles indentation (`INDENT`/`DEDENT`), string
  literals, annotations, all keywords
- `parser/` module: recursive-descent parser for:
  - `extends`, `class_name`
  - `var` declarations (typed and untyped)
  - `const` declarations
  - `func` definitions (params, return type, body)
  - `signal` declarations
  - Basic statements: assignment, `if/elif/else`, `for`, `while`, `return`, `pass`
  - Basic expressions: literals, names, attribute access, subscript, binary/unary ops,
    function calls
- `ast/` module: all node types with `Span` fields
- CLI entry point: `gd2rust parse <file.gd>` prints pretty-printed AST (for debugging)
- Full unit tests for lexer (token-stream assertions) and parser (AST-shape assertions)

### Out of Scope
- Type inference, code generation, signals, `await`, `match`, inner classes

---

## Phase 2 — Type Inferrer + Basic Code Generation

**Goal:** Transpile simple GDScript classes (structs, vars, funcs, exports) to compilable
Rust.

### Deliverables
- `type_inferrer/` module: declaration scan + body inference for all Phase 1 constructs
- Godot class DB loader (bundled `godot_class_db.json` generated from Godot 4.6.1)
- `codegen/` module:
  - `#[derive(GodotClass)]` struct emission
  - `fn init(...)` with default-value assignments
  - `#[func]` public method emission
  - Private helper method emission
  - `#[export]` / `#[export_range]` field annotations
  - `const` items
  - Control flow: `if`, `for`/`range`, `while`, `return`
  - Built-in calls: `print`, `push_error`, `abs`, `min`, `max`, `clamp`, `len`
- `emitter/` module: write single-crate Cargo workspace + `.gdextension` manifest
- Snapshot tests: 10+ fixture `.gd` files with checked-in `.rs` snapshots
- Compile tests: `cargo check` on all snapshots in CI

### Out of Scope
- Virtual methods, signals, `await`, `match`, inner classes, `@onready`, `@tool`

---

## Phase 3 — Signals + Virtual Methods + Annotations

**Goal:** Transpile the full reactive/event-driven pattern common in Godot games.

### Deliverables
- Signal definitions → `#[signal]` declarations
- Signal emission → `emit_signal` with `to_variant()` wrapping
- Signal connections → `connect` / `disconnect` / one-shot flags
- Virtual method mapping: `_ready`, `_process`, `_physics_process`, `_input`,
  `_unhandled_input`, `_draw`, `_enter_tree`, `_exit_tree`, `_notification`
- `@onready` → `Option<Gd<T>>` field + `fn ready()` assignment
- `@tool` → `#[class(tool)]`
- `@export_enum` annotation
- `match` statement (including `_` wildcard and enum-variant patterns)
- Inner classes (nested `class` blocks)
- `static var` → `AtomicI64` / `Mutex`-wrapped global
- New fixtures: signal patterns, `@onready` nodes, virtual method overrides
- Updated snapshot + compile tests for all new constructs

### Out of Scope
- `await`, coroutines, complex `match` guards

---

## Phase 4 — Coroutine / Await Transformation

**Goal:** Transpile async GDScript patterns using `gdext_coroutines`.

### Deliverables
- Detect functions containing `await` → annotate with `#[coroutine]`
- `await signal_expr` → `co_await!(signal_expr)`
- `await get_tree().create_timer(t).timeout` → timer helper + `co_await!`
- `await` on user-defined coroutine functions
- `gdext_coroutines` dependency added to emitted `Cargo.toml`
- Diagnostic for unsupported `await` patterns (recursive coroutines, `Callable.call()`)
- Fixtures: timer delays, signal-chained awaits, loop-with-await
- Snapshot + compile tests for all coroutine fixtures

### Out of Scope
- Recursive coroutines (emit warning, suggest manual rewrite)

---

## Phase 5 — Full Expression Coverage + Built-in API + Polish

**Goal:** Cover the long tail of GDScript expressions and API calls needed for real
game projects.

### Deliverables
- Full built-in API call translation table (see `gdscript-mapping.md`)
  - `$NodePath` / `%UniqueNode` shorthand
  - `Input`, `InputMap`, `AudioServer`, `RenderingServer`, singletons
  - `Vector2` / `Vector3` method calls (`.normalized()`, `.length()`, `.dot()`, etc.)
  - `Array` methods (`.append()`, `.pop_back()`, `.sort()`, `.filter()`, `.map()`)
  - `Dictionary` methods (`.has()`, `.get()`, `.keys()`, `.values()`)
  - `GString` methods (`.to_lower()`, `.split()`, `.contains()`, `.format()`)
- Lambda / `Callable` creation (`func(x): return x * 2` → `Callable::from_fn(...)`)
- Ternary expression (`x if cond else y`)
- Multi-assignment (`var a := 1; var b := 2`)
- `enum` with explicit values
- Type-cast expressions (`x as int`)
- `is` / `has_method` instance checks
- `super.method()` calls
- `set_`/`get_` property setters/getters (GDScript `setget` / setter/getter in Godot 4)
- Negative tests: invalid GDScript → actionable error diagnostics
- Round-trip integration test harness (headless Godot + generated DLL)
- `gd2rust` binary: final CLI flags (`--output-dir`, `--godot-version`, `--verbose`)
- `rustfmt` post-processing of all generated output

---

## Milestones Summary

| Phase | Focus | Exit Criteria |
|-------|-------|---------------|
| 1 | Lexer + Parser | All unit tests pass; CLI prints valid AST |
| 2 | Type Inferrer + Basic Codegen | Snapshots pass; `cargo check` green |
| 3 | Signals + Virtual Methods | Signal round-trip fixtures compile |
| 4 | Coroutines / await | Coroutine fixtures compile and `co_await!` works |
| 5 | Full coverage + Polish | Integration tests pass in headless Godot |

---

## Future / Stretch Goals (Post Phase 5)

- **Watch mode** — `gd2rust watch` re-transpiles changed `.gd` files on save
- **LSP diagnostics** — emit JSON diagnostics compatible with VS Code / Zed problem matchers
- **GDScript 2.0 feature parity** — pattern-matching guards, typed lambda params
- **Custom Godot build support** — accept a custom `extension_api.json` for modded engines
- **Cargo feature flags** — emit `#[cfg(feature = "...")]` for conditional compilation
- **Source maps** — map generated Rust line numbers back to GDScript line numbers for
  debugging
- **WASM target support** — see below
- **Alternate language backends (e.g. C#)** — see below

---

## WASM / Web Target (Future Consideration)

### Recommended workflow today

The expected approach for projects that need both native and web exports is to ship
**GDScript on web** and **transpiled Rust on native**. The same `.gd` sources are used
for the web build unchanged; `gd2rust` only adds a GDExtension that native builds load.
No transpiler changes are needed to support this workflow — it works today by design.

### When WASM output would be worthwhile

A dedicated WASM output mode becomes valuable if a team wants identical Rust logic on all
platforms — for example, deterministic simulation code that must match bit-for-bit between
a native server and a web client. This is a niche but real use case.

### What WASM support would require

The pipeline stages (Lexer, Parser, Type Inferrer, Code Gen) are entirely platform-agnostic
and need no changes. Only the **Project Emitter** and surrounding build infrastructure
would need additions:

| Area | Change needed |
|------|--------------|
| `.gdextension` manifest | Add `web.debug.wasm32` and `web.release.wasm32` library entries |
| Build target | `wasm32-unknown-emscripten` (must match Godot's bundled Emscripten version) |
| Static variables | `#[cfg(target_arch = "wasm32")]` guard: replace `AtomicI64`/`Mutex` with `Cell`/`RefCell` for single-threaded WASM |
| `gdext_coroutines` | Verify compatibility with Emscripten target before enabling |
| CLI | `--target web` flag that switches emitter to WASM mode |
| CI | Separate WASM compile job; integration tests against headless Godot web runner |

### WASM and IP protection

WASM is more reversible than native x86-64 — tools like `wasm-decompile` and `wasm2wat`
produce readable output. Teams choosing WASM output for IP protection should be aware the
protection level is meaningfully lower than a native binary, though still better than
shipping plain GDScript text.

### Tracking

WASM output is **not planned for Phases 1–5**. It is a stretch goal to be reconsidered
after Phase 5 ships and the core pipeline is stable. The groundwork (platform-agnostic
pipeline, split native/web workflow) is laid from day one.

---

## Alternate Language Backends (Future Consideration)

The frontend/backend split described in `docs/architecture.md` means the Lexer, Parser,
AST, Class Registry, and type inference logic are all reusable for any output language.
Only the type mapping, Code Generator, and Project Emitter need to be replaced.

### C# as an example backend

Godot 4 has first-class C# support via .NET. A C# backend would:

| Area | Change needed |
|------|--------------|
| Type mapping | `int`→`long`, `float`→`double`, `String`→`string`, class `Foo`→`Foo` (direct inheritance, no `Gd<T>` wrapper) |
| Code Generator | `[GlobalClass]`, `[Export]`, `public override` virtual methods, `[Signal]` delegate declarations |
| Project Emitter | `.csproj` file; no `.gdextension` manifest needed (C# is a first-class Godot scripting language) |

The `TypeMap` trait (see `architecture.md`) is the designed plug-in point. Implementing
it for a new target language is the only frontend change required.

### C# and IP protection

.NET IL is highly decompilable (ILSpy, dnSpy produce near-source-quality output). A C#
backend does not serve the IP protection goal. It may still be useful as a migration aid
— converting a GDScript project to idiomatic C# for teams that prefer that workflow.

### Tracking

Alternate language backends are **not planned for Phases 1–5**. The architecture is
designed to support them without rework; no additional groundwork is needed beyond what
is already in place.
