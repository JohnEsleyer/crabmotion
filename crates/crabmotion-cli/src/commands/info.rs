use std::fs;
use std::path::Path;
use anyhow::Result;
use crabmotion_compiler::parse_source;
use crabmotion_ir::TimelineIR;

pub fn execute(path: &Path) -> Result<()> {
    let source = fs::read_to_string(path)?;
    let project = parse_source(&source).map_err(|d| anyhow::anyhow!("{}", d.render(&source)))?;
    let ir = TimelineIR::from_project_with_base(&project, path.parent());

    println!("================ Crabmotion Timeline Info ================");
    println!("File:         {}", path.display());
    println!("Resolution:   {}x{}", ir.width, ir.height);
    println!("FPS:          {}", ir.fps);
    println!("Duration:     {:.2}s ({} frames)", ir.total_duration, (ir.total_duration * ir.fps).round() as u64);
    println!("Background:   {}", ir.background);
    println!("Items:        {}", ir.items.len());
    println!("Audio Tracks: {}", ir.audio_tracks.len());
    println!("----------------------------------------------------------");
    for (idx, item) in ir.items.iter().enumerate() {
        println!("  [{:>2}] {:>5.2}s .. {:>5.2}s  ({:?})", idx + 1, item.start_time, item.end_time, std::mem::discriminant(&item.kind));
    }
    if !ir.audio_tracks.is_empty() {
        println!("---------------------- Audio Tracks ----------------------");
        for (idx, a) in ir.audio_tracks.iter().enumerate() {
            println!("  [A{:>2}] {:>5.2}s .. {:>5.2}s  src='{}' (muted={})", idx + 1, a.start_time, a.end_time, a.src, a.muted);
        }
    }
    println!("==========================================================");

    Ok(())
}
