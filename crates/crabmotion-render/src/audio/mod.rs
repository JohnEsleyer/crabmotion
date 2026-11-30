use crabmotion_ir::evaluator::eval_expr;
use crabmotion_ir::ResolvedAudio;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;

pub struct AudioMixer;

impl AudioMixer {
    fn decode_segment(
        src: &str,
        source_offset: f64,
        segment_duration: Option<f64>,
    ) -> Vec<f32> {
        if !Path::new(src).exists() {
            eprintln!("[Crabmotion Audio] Source file not found: '{}'", src);
            return Vec::new();
        }

        let mut args: Vec<String> = vec!["-v".into(), "error".into()];
        if source_offset > 0.0 {
            args.extend(["-ss".into(), format!("{source_offset:.6}")]);
        }
        args.extend(["-i".into(), src.to_string()]);
        if let Some(dur) = segment_duration {
            if dur > 0.0 {
                args.extend(["-t".into(), format!("{dur:.6}")]);
            }
        }
        args.extend([
            "-vn".into(),
            "-f".into(),
            "f32le".into(),
            "-acodec".into(),
            "pcm_f32le".into(),
            "-ar".into(),
            SAMPLE_RATE.to_string(),
            "-ac".into(),
            CHANNELS.to_string(),
            "-".into(),
        ]);

        let mut child = match Command::new("ffmpeg")
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(err) => {
                eprintln!("[Crabmotion Audio] Failed to spawn ffmpeg for '{}': {}", src, err);
                return Vec::new();
            }
        };

        let mut raw = Vec::new();
        if let Some(mut stdout) = child.stdout.take() {
            let _ = stdout.read_to_end(&mut raw);
        }
        let _ = child.wait();

        let mut samples = Vec::with_capacity(raw.len() / 4);
        for chunk in raw.chunks_exact(4) {
            let val = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            samples.push(if val.is_finite() { val } else { 0.0 });
        }
        samples
    }

    pub fn mix_tracks(tracks: &[ResolvedAudio], total_duration: f64) -> Option<Vec<f32>> {
        if tracks.is_empty() || total_duration <= 0.0 {
            return None;
        }

        let total_frames = (total_duration * SAMPLE_RATE as f64).round() as usize;
        if total_frames == 0 {
            return None;
        }

        let mut mix_buf = vec![0.0f32; total_frames * CHANNELS as usize];
        let mut decoded_cache: HashMap<(String, u64, Option<u64>), Vec<f32>> = HashMap::new();
        let mut has_any_audio = false;

        for track in tracks {
            if track.muted {
                continue;
            }
            let track_start = track.start_time.max(0.0);
            let track_end = track.end_time.min(total_duration);
            let track_dur = track_end - track_start;
            if track_dur <= 0.0 {
                continue;
            }

            let seg_dur_opt = if track.loop_audio { None } else { Some(track_dur) };
            let cache_key = (
                track.src.clone(),
                track.source_offset.to_bits(),
                seg_dur_opt.map(f64::to_bits),
            );

            let samples = decoded_cache.entry(cache_key).or_insert_with(|| {
                Self::decode_segment(&track.src, track.source_offset, seg_dur_opt)
            });

            let src_frames = samples.len() / CHANNELS as usize;
            if src_frames == 0 {
                continue;
            }
            has_any_audio = true;

            let start_frame = (track_start * SAMPLE_RATE as f64).round() as usize;
            let end_frame = ((track_end * SAMPLE_RATE as f64).round() as usize).min(total_frames);

            let pan = track.pan.clamp(-1.0, 1.0);
            let gain_l = if pan > 0.0 { 1.0 - pan } else { 1.0 };
            let gain_r = if pan < 0.0 { 1.0 + pan } else { 1.0 };

            for out_frame in start_frame..end_frame {
                let rel_frame = out_frame - start_frame;
                let src_frame = if track.loop_audio {
                    rel_frame % src_frames
                } else if rel_frame < src_frames {
                    rel_frame
                } else {
                    break;
                };

                let local_t = rel_frame as f64 / SAMPLE_RATE as f64;
                let mut gain = eval_expr(&track.volume, local_t as f32).max(0.0);

                if let Some(fi) = track.fade_in {
                    if fi > 0.0 && local_t < fi {
                        gain *= (local_t / fi).clamp(0.0, 1.0) as f32;
                    }
                }
                if let Some(fo) = track.fade_out {
                    if fo > 0.0 && local_t > track_dur - fo {
                        gain *= ((track_dur - local_t) / fo).clamp(0.0, 1.0) as f32;
                    }
                }
                if let Some(tfi) = track.transition_fade_in {
                    if tfi > 0.0 && local_t < tfi {
                        gain *= (local_t / tfi).clamp(0.0, 1.0) as f32;
                    }
                }
                if let Some(tfo) = track.transition_fade_out {
                    if tfo > 0.0 && local_t > track_dur - tfo {
                        gain *= ((track_dur - local_t) / tfo).clamp(0.0, 1.0) as f32;
                    }
                }

                let s_idx = src_frame * 2;
                let d_idx = out_frame * 2;
                mix_buf[d_idx] += samples[s_idx] * gain * gain_l;
                mix_buf[d_idx + 1] += samples[s_idx + 1] * gain * gain_r;
            }
        }

        if !has_any_audio {
            return None;
        }

        // Soft limiter to prevent harsh digital clipping when compositing multiple tracks
        for s in &mut mix_buf {
            if s.abs() > 0.95 {
                *s = s.tanh();
            }
        }

        Some(mix_buf)
    }

    pub fn write_wav_16bit<P: AsRef<Path>>(samples: &[f32], path: P) -> io::Result<()> {
        let file = File::create(path)?;
        let mut w = BufWriter::new(file);

        let data_bytes = (samples.len() * 2) as u32;
        let riff_size = 36u32.saturating_add(data_bytes);
        let byte_rate = SAMPLE_RATE * CHANNELS as u32 * 2;
        let block_align = CHANNELS * 2;

        w.write_all(b"RIFF")?;
        w.write_all(&riff_size.to_le_bytes())?;
        w.write_all(b"WAVE")?;
        w.write_all(b"fmt ")?;
        w.write_all(&16u32.to_le_bytes())?;
        w.write_all(&1u16.to_le_bytes())?; // PCM
        w.write_all(&CHANNELS.to_le_bytes())?;
        w.write_all(&SAMPLE_RATE.to_le_bytes())?;
        w.write_all(&byte_rate.to_le_bytes())?;
        w.write_all(&block_align.to_le_bytes())?;
        w.write_all(&16u16.to_le_bytes())?;
        w.write_all(b"data")?;
        w.write_all(&data_bytes.to_le_bytes())?;

        for &sample in samples {
            let pcm = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            w.write_all(&pcm.to_le_bytes())?;
        }
        w.flush()?;
        Ok(())
    }
}

pub fn render_audio_to_wav<P: AsRef<Path>>(
    tracks: &[ResolvedAudio],
    total_duration: f64,
    path: P,
) -> io::Result<bool> {
    match AudioMixer::mix_tracks(tracks, total_duration) {
        Some(samples) => {
            AudioMixer::write_wav_16bit(&samples, path)?;
            Ok(true)
        }
        None => Ok(false),
    }
}
