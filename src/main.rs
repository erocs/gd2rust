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

    /// Replace the bundled extension_api.json with a custom Godot API dump.
    #[arg(long, value_name = "PATH")]
    godot_api: Option<PathBuf>,

    /// Supplement the class DB with a third-party extension API file (repeatable).
    #[arg(long, value_name = "PATH")]
    extension_api: Vec<PathBuf>,

    /// Print verbose output.
    #[arg(short, long)]
    verbose: bool,

    /// Godot version string (e.g. "4.6.1").
    #[arg(long, default_value = "4.6.1")]
    godot_version: String,

    /// Run rustfmt on generated files.
    #[arg(long)]
    format: bool,
}

fn main() {
    let args = Args::parse();

    use gd2rust::class_registry::RegistryConfig;
    use gd2rust::emitter::EmitterConfig;
    use gd2rust::pipeline::PipelineConfig;
    use gd2rust::backends::rust_gdext::rust_gdext_pipeline;

    let mut registry_config = RegistryConfig {
        builtin_db: args.godot_api,
        extension_apis: args.extension_api,
        source_files: args.files.clone(),
    };
    registry_config.source_files = args.files.clone();

    let emitter_config = EmitterConfig {
        output_dir: args.output.clone(),
        project_name: args.name.clone(),
        format: args.format,
        platforms: vec![],
    };

    let config = PipelineConfig {
        registry_config,
        transpile_files: args.files,
        emitter_config,
    };

    let pipeline = rust_gdext_pipeline().with_verbose(args.verbose);
    match pipeline.run(config) {
        Ok(result) => {
            if args.verbose {
                eprintln!("Generated {} file(s)", result.emit_output.written_files.len());
                for w in &result.warnings {
                    eprintln!("warning: {}", w.message);
                }
            }
            eprintln!("Output written to: {}", args.output.display());
        }
        Err(diagnostics) => {
            for d in &diagnostics {
                let file = d.span.file.display();
                let line = d.span.line;
                if line > 0 {
                    eprintln!("error: {}:{}: {}", file, line, d.message);
                } else {
                    eprintln!("error: {}", d.message);
                }
            }
            std::process::exit(1);
        }
    }
}
