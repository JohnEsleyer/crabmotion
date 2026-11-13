use std::fs;
use std::path::Path;
use anyhow::{bail, Result};
use crabmotion_compiler::parse_source;

pub fn execute(path: &Path) -> Result<()> {
    println!("Checking '{}'...", path.display());
    let source = fs::read_to_string(path)?;

    match parse_source(&source) {
        Ok(project) => {
            println!("Syntax OK! Parsed {} items and {} components.", project.items.len(), project.components.len());
            Ok(())
        }
        Err(diag) => {
            eprintln!("{}", diag.render(&source));
            bail!("Validation failed due to compiler errors.");
        }
    }
}
