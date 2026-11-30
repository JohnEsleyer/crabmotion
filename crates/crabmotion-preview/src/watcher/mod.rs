use anyhow::Result;
use crabmotion_compiler::parse_source;
use crabmotion_ir::{evaluate_scene, TimelineIR};
use crabmotion_layout::compute_layout;
use crabmotion_render::Renderer;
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
    let mut current_ir = TimelineIR::from_project_with_base(&project, Some(watch_dir));
    let mut renderer = Renderer::new();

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
            resize: true,
            scale: minifb::Scale::X1,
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
    let mut window_buffer: Vec<u32> = Vec::new();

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
                            current_ir = TimelineIR::from_project_with_base(&new_project, Some(watch_dir));
                            renderer.clear_cache();
                            window.limit_update_rate(Some(Duration::from_secs_f64(1.0 / current_ir.fps)));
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

        let fb = renderer.render(&scene);

        // Responsive letterboxed presentation according to window dimensions
        let (win_w, win_h) = window.get_size();
        let win_w = win_w.max(1);
        let win_h = win_h.max(1);

        if window_buffer.len() != win_w * win_h {
            window_buffer.resize(win_w * win_h, 0);
        }
        window_buffer.fill(0); // Clear to black for letterboxing / pillarboxing

        let video_w = current_ir.width as f32;
        let video_h = current_ir.height as f32;

        let scale_x = win_w as f32 / video_w;
        let scale_y = win_h as f32 / video_h;
        let fit_scale = scale_x.min(scale_y);

        let target_w = ((video_w * fit_scale).round() as usize).max(1).min(win_w);
        let target_h = ((video_h * fit_scale).round() as usize).max(1).min(win_h);

        let offset_x = (win_w.saturating_sub(target_w)) / 2;
        let offset_y = (win_h.saturating_sub(target_h)) / 2;

        let src_w = fb.width as usize;
        let src_h = fb.height as usize;

        for dest_y in 0..target_h {
            let src_y = (dest_y * src_h / target_h).min(src_h - 1);
            let row_offset_win = (offset_y + dest_y) * win_w + offset_x;
            let row_offset_src = src_y * src_w * 4;

            for dest_x in 0..target_w {
                let src_x = (dest_x * src_w / target_w).min(src_w - 1);
                let pixel_idx = row_offset_src + src_x * 4;
                let r = fb.data[pixel_idx] as u32;
                let g = fb.data[pixel_idx + 1] as u32;
                let b = fb.data[pixel_idx + 2] as u32;
                window_buffer[row_offset_win + dest_x] = (r << 16) | (g << 8) | b;
            }
        }

        // Update window title with live timecode
        let status = if is_playing { "PLAYING" } else { "PAUSED" };
        window.set_title(&format!(
            "Crabmotion Preview [{}] - {:>5.2}s / {:>5.2}s ({}x{})",
            status, playhead, current_ir.total_duration, win_w, win_h
        ));

        window.update_with_buffer(&window_buffer, win_w, win_h)?;
    }

    Ok(())
}
