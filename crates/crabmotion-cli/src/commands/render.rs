use std::fs;
use std::path::Path;
use anyhow::Result;
use crabmotion_compiler::parse_source;
use crabmotion_ir::{evaluate_scene, TimelineIR};
use crabmotion_layout::compute_layout;
use crabmotion_render::{write_framebuffer_to_ppm, FfmpegPipe, Renderer};

pub fn execute(input_path: &Path, output_path: &Path) -> Result<()> {
    let source = fs::read_to_string(input_path)?;
    let project = parse_source(&source).map_err(|d| anyhow::anyhow!("{}", d.render(&source)))?;
    let ir = TimelineIR::from_project_with_base(&project, input_path.parent());

    let is_video_output = output_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|s| matches!(s.to_lowercase().as_str(), "mp4" | "mov" | "webm" | "mkv"))
        .unwrap_or(false);

    let total_frames = (ir.total_duration * ir.fps).round() as usize;
    if total_frames == 0 {
        println!("Timeline has 0 frames (duration {:.2}s). Nothing to render.", ir.total_duration);
        return Ok(());
    }

    println!("Rendering {} frames at {} fps to '{}'...", total_frames, ir.fps, output_path.display());

    let dt = 1.0 / ir.fps;
    let mut renderer = Renderer::new();

    if is_video_output {
        if let Some(parent) = output_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut pipe = FfmpegPipe::open(output_path, ir.width, ir.height, ir.fps)?;
        for frame_idx in 0..total_frames {
            let t = frame_idx as f64 * dt;
            let mut scene = evaluate_scene(&ir, t);
            compute_layout(&mut scene);

            let fb = renderer.render(&scene);
            pipe.write_frame(&fb.data)?;

            if frame_idx % 30 == 0 || frame_idx + 1 == total_frames {
                let progress = (frame_idx + 1) as f32 / total_frames as f32 * 100.0;
                println!("  [Render -> FFmpeg] Frame {:>5}/{} ({:>5.1}%) at t = {:>5.2}s", frame_idx + 1, total_frames, progress, t);
            }
        }
        pipe.finish()?;
    } else {
        fs::create_dir_all(output_path)?;
        for frame_idx in 0..total_frames {
            let t = frame_idx as f64 * dt;
            let mut scene = evaluate_scene(&ir, t);
            compute_layout(&mut scene);

            let fb = renderer.render(&scene);
            let out_filename = format!("frame_{:05}.ppm", frame_idx);
            let out_file = output_path.join(out_filename);
            write_framebuffer_to_ppm(&fb, &out_file)?;

            if frame_idx % 30 == 0 || frame_idx + 1 == total_frames {
                let progress = (frame_idx + 1) as f32 / total_frames as f32 * 100.0;
                println!("  [Render -> PPM] Frame {:>5}/{} ({:>5.1}%) at t = {:>5.2}s", frame_idx + 1, total_frames, progress, t);
            }
        }
    }

    println!("Rendering finished successfully!");
    Ok(())
}
