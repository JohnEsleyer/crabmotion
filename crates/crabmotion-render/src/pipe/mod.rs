use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

pub struct FfmpegPipe {
    child: Child,
}

impl FfmpegPipe {
    pub fn open<P: AsRef<Path>>(output_path: P, width: u32, height: u32, fps: f64) -> io::Result<Self> {
        let ext = output_path
            .as_ref()
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let mut args: Vec<String> = vec![
            "-y".into(),
            "-f".into(),
            "rawvideo".into(),
            "-pixel_format".into(),
            "rgba".into(),
            "-video_size".into(),
            format!("{}x{}", width, height),
            "-framerate".into(),
            format!("{}", fps),
            "-i".into(),
            "-".into(),
        ];

        if ext == "webm" {
            args.extend([
                "-c:v".into(),
                "libvpx-vp9".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-b:v".into(),
                "0".into(),
                "-crf".into(),
                "24".into(),
            ]);
        } else {
            args.extend([
                "-c:v".into(),
                "libx264".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-preset".into(),
                "veryfast".into(),
                "-crf".into(),
                "18".into(),
            ]);
        }

        args.push(output_path.as_ref().to_string_lossy().into_owned());

        let child = Command::new("ffmpeg")
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;

        Ok(Self { child })
    }

    pub fn write_frame(&mut self, rgba_data: &[u8]) -> io::Result<()> {
        if let Some(stdin) = self.child.stdin.as_mut() {
            stdin.write_all(rgba_data)?;
            stdin.flush()?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> io::Result<()> {
        if let Some(stdin) = self.child.stdin.take() {
            drop(stdin);
        }
        let status = self.child.wait()?;
        if !status.success() {
            return Err(io::Error::new(io::ErrorKind::Other, "FFmpeg process failed"));
        }
        Ok(())
    }
}
