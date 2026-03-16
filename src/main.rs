use clap::Parser;
use std::path::PathBuf;

/// GDScript-to-Rust transpiler targeting the gdext crate (Godot 4.6.1).
#[derive(Parser, Debug)]
#[command(name = "gd2rust", version, about)]
struct Args {
    /// GDScript source files to transpile (also scanned for class declarations).
    #[arg(required = true)]
    files: Vec<PathBuf>,

    /// Output directory for the generated Rust project.
    #[arg(short, long, default_value = "output")]
    output: PathBuf,

    /// Name of the generated GDExtension project.
    #[arg(short, long, default_value = "my_game")]
    name: String,

    /// Replace the bundled godot_class_db.json with a custom Godot API dump.
    #[arg(long, value_name = "PATH")]
    godot_api: Option<PathBuf>,

    /// Supplement the class DB with a third-party extension API file (repeatable).
    #[arg(long, value_name = "PATH")]
    extension_api: Vec<PathBuf>,
}

fn main() {
    let _args = Args::parse();
    todo!("Phase 1: implement pipeline entrypoint — see docs/api/pipeline.md");
}
