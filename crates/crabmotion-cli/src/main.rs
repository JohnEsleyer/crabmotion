use std::env;
use std::path::PathBuf;
use anyhow::{bail, Result};

mod commands;

fn print_usage() {
    println!(r#"Crabmotion CLI - Native Code-Driven Motion Engine

USAGE:
    crabmotion <COMMAND> [OPTIONS]

COMMANDS:
    check  <file.motion>                      Validate syntax and check diagnostics
    info   <file.motion>                      Print timeline track alignment & properties
    render <file.motion> -o <output_dir>      Render frames to PPM images
"#);
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        return Ok(());
    }

    match args[1].as_str() {
        "check" => {
            if args.len() < 3 { bail!("Missing input file. Example: crabmotion check input.motion"); }
            commands::check::execute(&PathBuf::from(&args[2]))?;
        }
        "info" => {
            if args.len() < 3 { bail!("Missing input file. Example: crabmotion info input.motion"); }
            commands::info::execute(&PathBuf::from(&args[2]))?;
        }
        "render" => {
            if args.len() < 3 { bail!("Missing input file. Example: crabmotion render input.motion -o output/"); }
            let input = PathBuf::from(&args[2]);
            let mut output = PathBuf::from("dist");
            let mut i = 3;
            while i < args.len() {
                if args[i] == "-o" && i + 1 < args.len() {
                    output = PathBuf::from(&args[i + 1]);
                    i += 1;
                }
                i += 1;
            }
            commands::render::execute(&input, &output)?;
        }
        "help" | "--help" | "-h" => {
            print_usage();
        }
        other => {
            bail!("Unknown command: '{other}'. Run 'crabmotion help' for usage.");
        }
    }

    Ok(())
}
