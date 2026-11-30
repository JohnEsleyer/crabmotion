use crabmotion_ir::ScaleMode;
use std::collections::{HashMap, VecDeque};
use std::io::{BufReader, Read};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::Arc;

const MAX_CACHED_FRAMES: usize = 30;
const MAX_FORWARD_SKIP: u64 = 15;

#[derive(Hash, Eq, PartialEq, Clone)]
struct StreamKey {
    src: String,
    width: u32,
    height: u32,
    fps_bits: u64,
    scale_mode: ScaleMode,
}

struct VideoStream {
    src: String,
    width: u32,
    height: u32,
    fps: f64,
    scale_mode: ScaleMode,
    child: Option<Child>,
    stdout: Option<BufReader<ChildStdout>>,
    next_frame_idx: u64,
    eof_reached: bool,
    failed: bool,
    last_frame: Option<Arc<Vec<u8>>>,
    cache: VecDeque<(u64, Arc<Vec<u8>>)>,
}

impl VideoStream {
    fn new(src: String, width: u32, height: u32, fps: f64, scale_mode: ScaleMode) -> Self {
        Self {
            src,
            width,
            height,
            fps: if fps > 0.0 { fps } else { 30.0 },
            scale_mode,
            child: None,
            stdout: None,
            next_frame_idx: 0,
            eof_reached: false,
            failed: false,
            last_frame: None,
            cache: VecDeque::with_capacity(MAX_CACHED_FRAMES),
        }
    }

    fn stop_process(&mut self) {
        self.stdout = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn start_process(&mut self, start_frame: u64) -> bool {
        self.stop_process();

        if !Path::new(&self.src).exists() {
            eprintln!("[Crabmotion Video] Source clip not found: '{}'", self.src);
            self.failed = true;
            return false;
        }

        let vf = match self.scale_mode {
            ScaleMode::Fit => format!(
                "fps={},scale={}:{}:force_original_aspect_ratio=decrease,pad={}:{}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1",
                self.fps, self.width, self.height, self.width, self.height
            ),
            ScaleMode::Fill => format!(
                "fps={},scale={}:{}:force_original_aspect_ratio=increase,crop={}:{},setsar=1",
                self.fps, self.width, self.height, self.width, self.height
            ),
            ScaleMode::Stretch => format!(
                "fps={},scale={}:{},setsar=1",
                self.fps, self.width, self.height
            ),
        };

        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-v", "error"]);
        if start_frame > 0 {
            let seek_sec = start_frame as f64 / self.fps;
            cmd.args(["-ss", &format!("{seek_sec:.6}")]);
        }
        cmd.args([
            "-i",
            &self.src,
            "-vf",
            &vf,
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

        match cmd.spawn() {
            Ok(mut child) => {
                if let Some(stdout) = child.stdout.take() {
                    self.stdout = Some(BufReader::new(stdout));
                    self.child = Some(child);
                    self.next_frame_idx = start_frame;
                    self.eof_reached = false;
                    true
                } else {
                    let _ = child.kill();
                    let _ = child.wait();
                    self.failed = true;
                    false
                }
            }
            Err(err) => {
                eprintln!("[Crabmotion Video] Failed to spawn ffmpeg for '{}': {}", self.src, err);
                self.failed = true;
                false
            }
        }
    }

    fn get_frame(&mut self, source_time: f64) -> Option<Arc<Vec<u8>>> {
        if self.width == 0 || self.height == 0 {
            return None;
        }

        let target_idx = (source_time.max(0.0) * self.fps + 1e-4).floor() as u64;

        if let Some((_, frame)) = self.cache.iter().find(|(idx, _)| *idx == target_idx) {
            return Some(Arc::clone(frame));
        }

        if self.failed {
            return self.last_frame.clone();
        }

        let need_reopen = if self.eof_reached && target_idx >= self.next_frame_idx {
            false
        } else {
            self.stdout.is_none()
                || target_idx < self.next_frame_idx
                || target_idx > self.next_frame_idx + MAX_FORWARD_SKIP
        };

        if need_reopen && !self.start_process(target_idx) {
            return self.last_frame.clone();
        }

        let frame_bytes = (self.width as usize) * (self.height as usize) * 4;
        while self.next_frame_idx <= target_idx && !self.eof_reached {
            let mut buf = vec![0u8; frame_bytes];
            let read_ok = if let Some(stdout) = self.stdout.as_mut() {
                stdout.read_exact(&mut buf).is_ok()
            } else {
                false
            };

            if read_ok {
                let frame = Arc::new(buf);
                let idx = self.next_frame_idx;
                self.next_frame_idx += 1;
                self.last_frame = Some(Arc::clone(&frame));
                if self.cache.len() >= MAX_CACHED_FRAMES {
                    self.cache.pop_front();
                }
                self.cache.push_back((idx, frame));
            } else {
                self.eof_reached = true;
                self.stop_process();
                if self.last_frame.is_none() {
                    self.failed = true;
                }
            }
        }

        if let Some((_, frame)) = self.cache.iter().find(|(idx, _)| *idx == target_idx) {
            Some(Arc::clone(frame))
        } else {
            self.last_frame.clone()
        }
    }
}

impl Drop for VideoStream {
    fn drop(&mut self) {
        self.stop_process();
    }
}

#[derive(Default)]
pub struct VideoCache {
    streams: HashMap<StreamKey, VideoStream>,
}

impl VideoCache {
    pub fn new() -> Self {
        Self {
            streams: HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        self.streams.clear();
    }

    pub fn get_frame(
        &mut self,
        src: &str,
        source_time: f64,
        width: u32,
        height: u32,
        fps: f64,
        scale_mode: ScaleMode,
    ) -> Option<Arc<Vec<u8>>> {
        let effective_fps = if fps > 0.0 { fps } else { 30.0 };
        let key = StreamKey {
            src: src.to_string(),
            width,
            height,
            fps_bits: effective_fps.to_bits(),
            scale_mode,
        };

        let stream = self.streams.entry(key).or_insert_with(|| {
            VideoStream::new(src.to_string(), width, height, effective_fps, scale_mode)
        });

        stream.get_frame(source_time)
    }
}
