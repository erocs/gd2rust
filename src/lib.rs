// gd2rust — GDScript-to-Rust transpiler targeting the gdext crate (Godot 4.6.1).
//
// Crate layout mirrors the pipeline stages:
//
//   Frontend (GDScript-specific, target-language agnostic):
//     shared          — Span, Diagnostic, InferredType, TypeEnv
//     class_registry  — pre-pass class DB (Godot built-ins + user .gd files)
//     lexer           — tokeniser; emits INDENT/DEDENT for indentation sensitivity
//     parser          — recursive-descent; produces ast::File
//     ast             — all AST node types
//     type_inferrer   — fills InferredType slots; annotates Func with is_virtual
//
//   Backend traits (swappable per output target):
//     type_map        — TypeMap trait: InferredType → target type string
//     api_map         — ApiMap trait: GDScript built-in call → target call string
//
//   Backend stages:
//     codegen         — emits GeneratedSource from typed AST + TypeMap + ApiMap
//     emitter         — writes GeneratedSource + project files to disk
//
//   Orchestration:
//     pipeline        — Pipeline, PipelineConfig, PipelineResult
//     backends        — concrete backend implementations (rust_gdext)
//
// See docs/api/overview.md for the full pipeline data-flow diagram.

pub mod shared;
pub mod class_registry;
pub mod scene_map;
pub mod scene_updater;
pub mod lexer;
pub mod parser;
pub mod ast;
pub mod type_inferrer;
pub mod type_map;
pub mod api_map;
pub mod codegen;
pub mod emitter;
pub mod pipeline;
pub mod backends;
