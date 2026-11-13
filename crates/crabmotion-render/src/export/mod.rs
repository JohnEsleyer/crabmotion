use crate::rasterizer::SoftwareRenderer;
use crabmotion_ir::graph::SceneGraph;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

pub fn render_frame_to_ppm<P: AsRef<Path>>(scene: &SceneGraph, path: P) -> io::Result<()> {
    let fb = SoftwareRenderer::render(scene);
    let mut file = File::create(path)?;

    // PPM header (P6 binary)
    writeln!(file, "P6")?;
    writeln!(file, "{} {}", fb.width, fb.height)?;
    writeln!(file, "255")?;

    // RGB slice (discard alpha for standard PPM)
    let mut rgb_bytes = Vec::with_capacity((fb.width * fb.height * 3) as usize);
    for chunk in fb.data.chunks_exact(4) {
        rgb_bytes.push(chunk[0]);
        rgb_bytes.push(chunk[1]);
        rgb_bytes.push(chunk[2]);
    }

    file.write_all(&rgb_bytes)?;
    Ok(())
}
