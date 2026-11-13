use anyhow::Result;
use crabmotion_compiler::parse_source;
use crabmotion_ir::{evaluate_scene, TimelineIR};
use crabmotion_layout::compute_layout;
use crabmotion_render::SoftwareRenderer;
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::fs;
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

pub fn watch_project<P: AsRef<Path>>(path: P) -> Result<()> {
    let target_path = path.as_ref().canonicalize().unwrap_or_else(|_| path.as_ref().to_path_buf());
    let watch_dir = target_path.parent().unwrap_or_else(|| Path::new("."));

    // Initial compilation
    let source = fs::read_to_string(&target_path)?;
    let project = parse_source(&source).map_err(|d| anyhow::anyhow!("{}", d.render(&source)))?;
    let mut current_ir = TimelineIR::from_project(&project);

    println!("==========================================================");
    println!("  Crabmotion Live Visual Preview Window");
    println!("  Target: {}", target_path.display());
    println!("  Controls:");
    println!("    [Space]       Play / Pause");
    println!("    [Left/Right]  Step 1 frame / Scrub");
    println!("    [R]           Rewind to 0.0s");
    println!("    [Esc]         Exit");
    println!("==========================================================\n");

    let mut window = Window::new(
        "Crabmotion Preview",
        current_ir.width as usize,
        current_ir.height as usize,
        WindowOptions {
            resize: false,
            scale: minifb::Scale::FitScreen,
            ..WindowOptions::default()
        },
    )?;

    window.limit_update_rate(Some(Duration::from_secs_f64(1.0 / current_ir.fps)));

    // File watcher setup (parent dir to catch atomic editor saves)
    let (tx, rx) = channel();
    let mut watcher = RecommendedWatcher::new(tx, Config::default())?;
    watcher.watch(watch_dir, RecursiveMode::NonRecursive)?;

    let mut playhead: f64 = 0.0;
    let mut is_playing = true;
    let mut last_frame_time = Instant::now();
    let mut last_file_event = Instant::now();
    let mut pixel_buffer = vec![0u32; (current_ir.width * current_ir.height) as usize];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let delta_sec = now.duration_since(last_frame_time).as_secs_f64();
        last_frame_time = now;

        // Hot Reload check
        if let Ok(Ok(Event { paths, .. })) = rx.try_recv() {
            let touches_target = paths.iter().any(|p| p.file_name() == target_path.file_name());
            if touches_target && last_file_event.elapsed() > Duration::from_millis(150) {
                last_file_event = Instant::now();
                if let Ok(new_source) = fs::read_to_string(&target_path) {
                    match parse_source(&new_source) {
                        Ok(new_project) => {
                            current_ir = TimelineIR::from_project(&new_project);
                            println!("[Hot Reload] Reloaded successfully at playhead t = {:.2}s", playhead);
                        }
                        Err(diag) => {
                            eprintln!("\n[Hot Reload Error] Retaining last valid frame:\n{}", diag.render(&new_source));
                        }
                    }
                }
            }
        }

        // Transport input
        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            is_playing = !is_playing;
        }

        let frame_step = 1.0 / current_ir.fps;
        if window.is_key_pressed(Key::Left, KeyRepeat::Yes) {
            is_playing = false;
            playhead = (playhead - frame_step).max(0.0);
        }
        if window.is_key_pressed(Key::Right, KeyRepeat::Yes) {
            is_playing = false;
            playhead = (playhead + frame_step).min(current_ir.total_duration);
        }
        if window.is_key_pressed(Key::R, KeyRepeat::No) {
            playhead = 0.0;
        }

        // Advance playhead
        if is_playing {
            playhead += delta_sec;
            if playhead >= current_ir.total_duration {
                playhead = 0.0;
            }
        }

        // Evaluate frame
        let mut scene = evaluate_scene(&current_ir, playhead);
        compute_layout(&mut scene);

        let fb = SoftwareRenderer::render(&scene);

        // Convert RGBA8 to 0RGB32 for window presentation
        for i in 0..pixel_buffer.len() {
            let r = fb.data[i * 4] as u32;
            let g = fb.data[i * 4 + 1] as u32;
            let b = fb.data[i * 4 + 2] as u32;
            pixel_buffer[i] = (r << 16) | (g << 8) | b;
        }

        // Update window title with live timecode
        let status = if is_playing { "PLAYING" } else { "PAUSED" };
        window.set_title(&format!(
            "Crabmotion Preview [{}] - {:>5.2}s / {:>5.2}s",
            status, playhead, current_ir.total_duration
        ));

        window.update_with_buffer(&pixel_buffer, current_ir.width as usize, current_ir.height as usize)?;
    }

    Ok(())
}
