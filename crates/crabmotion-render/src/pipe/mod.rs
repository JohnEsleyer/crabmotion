use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

pub struct FfmpegPipe {
    child: Child,
}

impl FfmpegPipe {
    pub fn open<P: AsRef<Path>>(
        output_path: P,
        width: u32,
        height: u32,
        fps: f64,
    ) -> io::Result<Self> {
        Self::open_with_audio(output_path, width, height, fps, None)
    }

    pub fn open_with_audio<P: AsRef<Path>>(
        output_path: P,
        width: u32,
        height: u32,
        fps: f64,
        audio_wav_path: Option<&Path>,
    ) -> io::Result<Self> {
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

        if let Some(wav_path) = audio_wav_path {
            args.extend(["-i".into(), wav_path.to_string_lossy().into_owned()]);
            args.extend(["-map".into(), "0:v:0".into(), "-map".into(), "1:a:0".into()]);
        }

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
            if audio_wav_path.is_some() {
                args.extend(["-c:a".into(), "libopus".into(), "-b:a".into(), "128k".into()]);
            }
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
            if audio_wav_path.is_some() {
                args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]);
            }
        }

        if audio_wav_path.is_some() {
            args.push("-shortest".into());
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
