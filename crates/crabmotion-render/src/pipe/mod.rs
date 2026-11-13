use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

pub struct FfmpegPipe {
    child: Child,
}

impl FfmpegPipe {
    pub fn open<P: AsRef<Path>>(output_path: P, width: u32, height: u32, fps: f64) -> io::Result<Self> {
        let child = Command::new("ffmpeg")
            .args([
                "-y",
                "-f", "rawvideo",
                "-pixel_format", "rgba",
                "-video_size", &format!("{}x{}", width, height),
                "-framerate", &format!("{}", fps),
                "-i", "-",
                "-c:v", "libx264",
                "-pix_fmt", "yuv420p",
                "-preset", "veryfast",
                "-crf", "18",
                output_path.as_ref().to_str().unwrap_or("output.mp4"),
            ])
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
