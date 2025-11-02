use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use ferro_compiler::Compiler;
use ferro_tools::diagnostics::{Diagnostic, Severity};
use ferro_tools::source::SourceFile;
use walkdir::WalkDir;

/// Ferro CLI — run, lint, or format source files or directories
#[derive(Parser, Debug)]
#[command(name = "ferro", version, about = "Ferro language toolkit")]
struct Cli {
    /// Subcommands (run, lint, fmt)
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run a Ferro script or multiple sources
    Run {
        /// One or more files or directories to run
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },

    /// Lint Ferro source files or directories
    Lint {
        /// One or more files or directories to lint
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },

    /// Format Ferro source files or directories
    Fmt {
        /// One or more files or directories to format
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
}

fn main() {
    if let Err(err) = run_cli() {
        eprintln!("error: {err:?}");
        std::process::exit(1);
    }
}

fn run_cli() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { paths } => run_sources(paths)?,
        Commands::Lint { paths } => lint_sources(paths)?,
        Commands::Fmt { paths } => format_sources(paths)?,
    }

    Ok(())
}

fn run_sources(paths: Vec<PathBuf>) -> Result<()> {
    let compiler = Compiler::new();

    for path in paths {
        if path.is_dir() {
            for entry in WalkDir::new(&path).into_iter() {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(err) => {
                        eprintln!("walk error: {err}");
                        continue;
                    }
                };

                let path = entry.path();
                if path.extension().map(|ext| ext == "ferro").unwrap_or(false) {
                    compile_file(path, &compiler)?;
                }
            }
        } else {
            compile_file(&path, &compiler)?;
        }
    }

    Ok(())
}

fn lint_sources(paths: Vec<PathBuf>) -> Result<()> {
    println!("linting not yet implemented for paths: {paths:?}");
    Ok(())
}

fn format_sources(paths: Vec<PathBuf>) -> Result<()> {
    println!("formatting not yet implemented for paths: {paths:?}");
    Ok(())
}

fn compile_file(path: &Path, compiler: &Compiler) -> Result<()> {
    let source_text =
        fs::read_to_string(path).with_context(|| format!("failed to read `{}`", path.display()))?;
    let name = path.to_string_lossy().into_owned();
    let name_arc: Arc<str> = name.clone().into_boxed_str().into();
    let text_arc: Arc<str> = source_text.clone().into_boxed_str().into();
    let source = SourceFile::new(name_arc, text_arc);
    let output = compiler.compile_source(&source);

    if output.diagnostics.is_empty() {
        println!(
            "compiled `{}` ({} functions)",
            name,
            output.bytecode.functions.len()
        );
    } else {
        println!("compiled `{}` with diagnostics:", name);
        print_diagnostics(&output.diagnostics, &source_text);
    }

    Ok(())
}

fn print_diagnostics(diagnostics: &[Diagnostic], source_text: &str) {
    for diag in diagnostics {
        let severity = match diag.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
            Severity::Hint => "hint",
        };

        if let Some(span) = diag.span {
            let snippet = &source_text.get(span.start..span.end).unwrap_or_default();
            println!(
                "{severity}: {} @{}..{} -> `{}`",
                diag.message, span.start, span.end, snippet
            );
        } else {
            println!("{severity}: {}", diag.message);
        }

        for note in &diag.notes {
            println!("  note: {note}");
        }
    }
}
