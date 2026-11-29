//! sigmaos-julia — SigmaOS Julia Project.toml parser CLI
#![forbid(unsafe_code)]
//! Parses Julia `Project.toml` files via `sigmaos_julia::JuliaProject`.

use sigmaos_julia::JuliaProject;
use std::env;
use std::fs;
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigmaos-julia <command> [args]");
    eprintln!("commands:");
    eprintln!("  parse <Project.toml>   parse a Julia project file");
    eprintln!("  deps <Project.toml>    list dependency names");
    exit(2);
}

fn load_project(path: &str) -> Result<JuliaProject, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    JuliaProject::from_toml_str(&text).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "parse" => {
                let p = load_project(&args[1])?;
                println!("name: {}", p.name);
                println!("uuid: {}", p.uuid);
                println!("version: {}", p.version);
                println!("dependencies: {}", p.dependencies.len());
                for (name, uuid) in &p.dependencies {
                    println!("  {name} = {uuid}");
                }
            }
            "deps" => {
                let p = load_project(&args[1])?;
                for name in p.dependency_names() {
                    println!("{name}");
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-julia: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
