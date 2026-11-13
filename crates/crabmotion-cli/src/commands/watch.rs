use anyhow::Result;
use crabmotion_preview::watch_project;
use std::path::Path;

pub fn execute(input_path: &Path) -> Result<()> {
    watch_project(input_path)
}
