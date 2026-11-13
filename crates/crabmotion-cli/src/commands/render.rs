use std::fs;
use std::path::Path;
use anyhow::Result;
use crabmotion_compiler::parse_source;
use crabmotion_ir::{evaluate_scene, TimelineIR};
use crabmotion_layout::compute_layout;
use crabmotion_render::render_frame_to_ppm;

pub fn execute(input_path: &Path, output_dir: &Path) -> Result<()> {
    let source = fs::read_to_string(input_path)?;
    let project = parse_source(&source).map_err(|d| anyhow::anyhow!("{}", d.render(&source)))?;
    let ir = TimelineIR::from_project(&project);

    fs::create_dir_all(output_dir)?;

    let total_frames = (ir.total_duration * ir.fps).round() as usize;
    println!("Rendering {} frames at {} fps to '{}'...", total_frames, ir.fps, output_dir.display());

    let dt = 1.0 / ir.fps;
    for frame_idx in 0..total_frames {
        let t = frame_idx as f64 * dt;
        let mut scene = evaluate_scene(&ir, t);
        compute_layout(&mut scene);

        let out_filename = format!("frame_{:05}.ppm", frame_idx);
        let out_file = output_dir.join(out_filename);
        render_frame_to_ppm(&scene, &out_file)?;

        if frame_idx % 30 == 0 || frame_idx + 1 == total_frames {
            let progress = (frame_idx + 1) as f32 / total_frames as f32 * 100.0;
            println!("  [Render] Frame {:>5}/{} ({:>5.1}%) at t = {:>5.2}s", frame_idx + 1, total_frames, progress, t);
        }
    }

    println!("Rendering finished successfully!");
    Ok(())
}
