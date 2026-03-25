# gd2rust — API Design Overview

These documents define the public API for every module in gd2rust. They exist to support
test-driven development: tests are written against these signatures before any
implementation exists. If an implementation decision forces a signature change, update
the doc and the tests together.

---

## Document Index

| Document | Module | What it defines |
|----------|--------|-----------------|
| `shared-types.md` | `shared` | `Span`, `Diagnostic`, `DiagnosticBag`, `InferredType`, `TypeEnv` |
| `class-registry.md` | `class_registry` | `ClassRegistry`, `ClassEntry`, `MethodEntry`, `PropertyEntry`, `SignalEntry` |
| `lexer.md` | `lexer` | `Token`, `Spanned<T>`, `lex()`, `LexError` |
| `parser.md` | `parser` | `parse()`, `ParseError` |
| `ast.md` | `ast` | All AST node types |
| `type-inferrer.md` | `type_inferrer` | `infer()`, `infer_with_scene_map()`, `TypeError` |
| `scene-map.md` | `scene_map` | `SceneMap`, `SceneMap::from_tscn()` |
| `type-map.md` | `type_map` | `TypeMap` trait |
| `api-map.md` | `api_map` | `ApiMap` trait, `MappedCall` |
| `codegen.md` | `codegen` | `generate()`, `GeneratedSource` |
| `emitter.md` | `emitter` | `emit()`, `EmitterConfig`, `EmitOutput`, `EmitError` |
| `scene-updater.md` | `scene_updater` | `update_scene()`, `UpdatedScene`, `ScriptClassMap` |
| `pipeline.md` | `pipeline` | `Pipeline`, `PipelineConfig`, `PipelineResult`, `rust_gdext_pipeline()` |

---

## Conventions

### Crate layout

```
gd2rust/
├── src/
│   ├── main.rs
│   ├── shared/        # Span, Diagnostic, InferredType, TypeEnv
│   ├── class_registry/
│   ├── lexer/
│   ├── parser/
│   ├── ast/
│   ├── type_inferrer/
│   ├── scene_map/         # .tscn parser; node-path → class-name lookup
│   ├── type_map/      # trait definition only; impls live in backends/
│   ├── api_map/       # trait definition only; impls live in backends/
│   ├── codegen/
│   ├── emitter/
│   ├── scene_updater/     # rewrites .tscn files to use Rust class names
│   ├── pipeline/          # Pipeline, PipelineConfig, PipelineResult
│   └── backends/
│       └── rust_gdext/    # TypeMap + ApiMap + CodeGen + Emitter impls + rust_gdext_pipeline()
└── tests/
    └── fixtures/
```

### Naming

- All public types use `PascalCase`; all public functions use `snake_case`
- Error types are named `<Stage>Error` (e.g. `LexError`, `ParseError`, `TypeError`)
- All types that reference source locations carry a `Span` or `Vec<Span>`

### Error recovery

Stages that can recover from errors return `(Output, Vec<Diagnostic>)` rather than
`Result<Output, Error>`. This allows the pipeline to collect all errors across all files
in a single run rather than stopping at the first failure.

Stages where a partial result is meaningless return `Result<Output, Vec<Diagnostic>>`.

| Stage | Return convention | Reason |
|-------|------------------|--------|
| Lexer | `(Vec<Spanned<Token>>, Vec<LexError>)` | Can recover and continue tokenizing |
| Parser | `(ast::File, Vec<ParseError>)` | Partial AST useful for later error reporting |
| Class Registry | `Result<ClassRegistry, Vec<RegistryError>>` | Unresolvable base class is fatal |
| Type Inferrer | `InferResult { file, type_env, diagnostics }` | Variant fallback keeps AST valid |
| Code Generator | `(GeneratedSource, Vec<CodegenError>)` | Matches lex/parse recovery pattern; `UnsupportedConstruct` is non-fatal (`is_fatal()` = false) and emits `// TODO`; fatal errors mean source is unusable |
| Project Emitter | `Result<EmitOutput, Vec<EmitError>>` | Partial write to disk is dangerous |
| Pipeline | `Result<PipelineResult, Vec<Diagnostic>>` | Aggregates all stage diagnostics; aborts before emit if any errors present |

### Spans on every node

Every AST node and every token carries a `Span`. Diagnostic messages always include a
`Span` so the user can navigate to the exact source location.

### The `Spanned<T>` wrapper

Lightweight values that need source location but are not full AST nodes (e.g. identifiers,
keyword positions) are wrapped in `Spanned<T>`:

```rust
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}
```

### Frontend / backend boundary

The frontend (`shared`, `class_registry`, `lexer`, `parser`, `ast`, `type_inferrer`)
depends only on GDScript. It never imports from `type_map`, `api_map`, `codegen`, or
`emitter`.

The backend (`type_map`, `api_map`, `codegen`, `emitter`) depends on the frontend's output
types but never on frontend implementation details.

---

## Pipeline Data Flow

The `Pipeline::run()` orchestrator drives all stages. The individual stage functions
are also callable directly for unit testing.

```
ClassRegistry::build(registry_config)
  → Result<ClassRegistry, Vec<RegistryError>>        (pre-pass, all files)

  ┌─ per file ──────────────────────────────────────────────────────────┐
  │                                                                     │
  │  lex(source, file)                                                  │
  │    → (Vec<Spanned<Token>>, Vec<LexError>)                           │
  │                                                                     │
  │  parse(tokens)                                                      │
  │    → (ast::File, Vec<ParseError>)                                   │
  │                                                                     │
  │  SceneMap::from_tscn(tscn_content)   (optional — if .tscn exists)  │
  │    → SceneMap                                                       │
  │                                                                     │
  │  infer_with_scene_map(file, &registry, scene_map)                   │
  │    → InferResult { file, type_env, diagnostics }                    │
  │                              ↓                                      │
  │              [frontend/backend boundary]                            │
  │                              ↓                                      │
  │  generate(&file, &type_env, &dyn TypeMap, &dyn ApiMap,              │
  │           &transpile_names)                                         │
  │    → (GeneratedSource, Vec<CodegenError>)                           │
  │                                                                     │
  └─────────────────────────────────────────────────────────────────────┘

emit(sources, config, registry.godot_version())
  → Result<EmitOutput, Vec<EmitError>>
```

### Error gates

The pipeline aborts (does not call `emit`) if any file produces an Error-level
diagnostic in the lex/parse/infer/generate stages. Warnings never abort. See
`pipeline.md` for the full stage-by-stage error policy.

### Using the pipeline as a library

```rust
// Simplest usage — standard Rust + gdext backend
let result = rust_gdext_pipeline().run(PipelineConfig {
    registry_config: RegistryConfig::with_sources(gd_files),
    emitter_config: EmitterConfig { output_dir, project_name, .. },
})?;
```
