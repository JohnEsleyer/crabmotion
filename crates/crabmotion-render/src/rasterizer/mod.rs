use crabmotion_ir::graph::{Color, SceneGraph, SceneNode};

pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>, // RGBA8
}

impl FrameBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; (width * height * 4) as usize],
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height { return; }
        let idx = ((y * self.width + x) * 4) as usize;
        
        let src_a = color.a;
        let dst_r = self.data[idx] as f32 / 255.0;
        let dst_g = self.data[idx + 1] as f32 / 255.0;
        let dst_b = self.data[idx + 2] as f32 / 255.0;
        let dst_a = self.data[idx + 3] as f32 / 255.0;

        // Alpha blending
        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a > 0.0 {
            let out_r = (color.r * src_a + dst_r * dst_a * (1.0 - src_a)) / out_a;
            let out_g = (color.g * src_a + dst_g * dst_a * (1.0 - src_a)) / out_a;
            let out_b = (color.b * src_a + dst_b * dst_a * (1.0 - src_a)) / out_a;

            self.data[idx] = (out_r.clamp(0.0, 1.0) * 255.0) as u8;
            self.data[idx + 1] = (out_g.clamp(0.0, 1.0) * 255.0) as u8;
            self.data[idx + 2] = (out_b.clamp(0.0, 1.0) * 255.0) as u8;
            self.data[idx + 3] = (out_a.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }

    pub fn clear(&mut self, color: Color) {
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = ((y * self.width + x) * 4) as usize;
                self.data[idx] = (color.r * 255.0) as u8;
                self.data[idx + 1] = (color.g * 255.0) as u8;
                self.data[idx + 2] = (color.b * 255.0) as u8;
                self.data[idx + 3] = (color.a * 255.0) as u8;
            }
        }
    }
}

pub struct SoftwareRenderer;

impl SoftwareRenderer {
    pub fn render(scene: &SceneGraph) -> FrameBuffer {
        let mut fb = FrameBuffer::new(scene.width, scene.height);
        fb.clear(scene.background);

        for node in &scene.nodes {
            match node {
                SceneNode::Box(b) => {
                    if let Some(mut color) = b.background {
                        color.a *= b.opacity;
                        let x_start = b.x.max(0.0) as u32;
                        let y_start = b.y.max(0.0) as u32;
                        let x_end = (b.x + b.width).min(scene.width as f32) as u32;
                        let y_end = (b.y + b.height).min(scene.height as f32) as u32;

                        for y in y_start..y_end {
                            for x in x_start..x_end {
                                fb.set_pixel(x, y, color);
                            }
                        }
                    }
                }
                SceneNode::Text(t) => {
                    // Draw a crisp representative bounding glyph bar for text
                    let mut col = t.color;
                    col.a *= t.opacity;
                    let x_start = t.x.max(0.0) as u32;
                    let y_start = t.y.max(0.0) as u32;
                    let glyph_w = (t.text.len() as f32 * t.font_size * 0.55).min(scene.width as f32);
                    let x_end = (t.x + glyph_w).min(scene.width as f32) as u32;
                    let y_end = (t.y + t.font_size).min(scene.height as f32) as u32;

                    for y in y_start..y_end {
                        for x in x_start..x_end {
                            fb.set_pixel(x, y, col);
                        }
                    }
                }
            }
        }

        fb
    }
}
