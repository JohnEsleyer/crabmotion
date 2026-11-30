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
    render <file.motion> [-o <output.mp4|dir>]  Render directly to MP4 (default: output.mp4) or frame directory
    watch  <file.motion>                        Live hot-reload file watcher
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
            let mut input: Option<PathBuf> = None;
            let mut output = PathBuf::from("output.mp4");
            let mut i = 2;
            while i < args.len() {
                if args[i] == "-o" || args[i] == "--output" {
                    if i + 1 >= args.len() {
                        bail!("Missing output path after '{}'.", args[i]);
                    }
                    output = PathBuf::from(&args[i + 1]);
                    i += 2;
                } else if input.is_none() {
                    input = Some(PathBuf::from(&args[i]));
                    i += 1;
                } else {
                    bail!("Unexpected argument: '{}'", args[i]);
                }
            }
            let input_path = input.ok_or_else(|| {
                anyhow::anyhow!("Missing input file. Example: crabmotion render video.motion")
            })?;
            commands::render::execute(&input_path, &output)?;
        }
        "watch" => {
            if args.len() < 3 { bail!("Missing input file. Example: crabmotion watch input.motion"); }
            commands::watch::execute(&PathBuf::from(&args[2]))?;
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
