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

use std::path::PathBuf;

/// Expand a list of input paths into a sorted list of `.gd` files.
///
/// Each entry that is a file is included as-is.  Each entry that is a
/// directory is walked recursively; every `.gd` file found is included.
/// The result is sorted and deduplicated.
pub fn expand_input_paths(inputs: &[PathBuf]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    for input in inputs {
        if input.is_dir() {
            collect_gd_files(input, &mut files);
        } else {
            files.push(input.clone());
        }
    }
    files.sort();
    files.dedup();
    files
}

fn collect_gd_files(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_gd_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("gd") {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod expand_input_paths_tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn touch(dir: &std::path::Path, rel: &str) -> PathBuf {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&p, "").unwrap();
        p
    }

    #[test]
    fn test_single_file_returned_unchanged() {
        let tmp = TempDir::new().unwrap();
        let f = touch(tmp.path(), "foo.gd");
        let result = expand_input_paths(&[f.clone()]);
        assert_eq!(result, vec![f]);
    }

    #[test]
    fn test_directory_finds_gd_files() {
        let tmp = TempDir::new().unwrap();
        touch(tmp.path(), "a.gd");
        touch(tmp.path(), "b.gd");
        touch(tmp.path(), "readme.txt");
        let result = expand_input_paths(&[tmp.path().to_path_buf()]);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|p| p.extension().unwrap() == "gd"));
    }

    #[test]
    fn test_directory_recurses_into_subdirectories() {
        let tmp = TempDir::new().unwrap();
        touch(tmp.path(), "root.gd");
        touch(tmp.path(), "sub/child.gd");
        touch(tmp.path(), "sub/deep/leaf.gd");
        let result = expand_input_paths(&[tmp.path().to_path_buf()]);
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_non_gd_files_excluded() {
        let tmp = TempDir::new().unwrap();
        touch(tmp.path(), "script.gd");
        touch(tmp.path(), "scene.tscn");
        touch(tmp.path(), "icon.png");
        let result = expand_input_paths(&[tmp.path().to_path_buf()]);
        assert_eq!(result.len(), 1);
        assert!(result[0].to_str().unwrap().ends_with("script.gd"));
    }

    #[test]
    fn test_result_is_sorted_and_deduplicated() {
        let tmp = TempDir::new().unwrap();
        let a = touch(tmp.path(), "a.gd");
        let b = touch(tmp.path(), "b.gd");
        // Pass the directory AND one of the files explicitly — duplicate must vanish.
        let result = expand_input_paths(&[b.clone(), tmp.path().to_path_buf(), a.clone()]);
        assert_eq!(result, vec![a, b]);
    }

    #[test]
    fn test_mixed_files_and_directories() {
        let tmp = TempDir::new().unwrap();
        let lone = touch(tmp.path(), "standalone.gd");
        let subdir = tmp.path().join("sub");
        fs::create_dir_all(&subdir).unwrap();
        let nested = touch(&subdir, "nested.gd");
        let result = expand_input_paths(&[lone.clone(), subdir]);
        let mut expected = vec![lone, nested];
        expected.sort();
        assert_eq!(result, expected);
    }
}
