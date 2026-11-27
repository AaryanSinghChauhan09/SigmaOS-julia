use clap::{Parser, Subcommand};
use sigmaos_julia::JuliaProject;
use std::fs;
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-julia", about = "Julia Project.toml parser")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse a Julia Project.toml file
    Parse { path: String },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Parse { path } => {
            let raw = fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("Failed to read {}: {}", path, e);
                process::exit(1);
            });
            match JuliaProject::from_toml_str(&raw) {
                Ok(proj) => println!("{} v{} ({} deps)", proj.name, proj.version, proj.dependencies.len()),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
    }
}
