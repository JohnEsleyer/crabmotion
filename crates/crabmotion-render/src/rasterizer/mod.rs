use crate::text_raster::rasterize_character;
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

    #[inline]
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height { return; }
        let idx = ((y * self.width + x) * 4) as usize;
        
        let src_a = color.a;
        let dst_r = self.data[idx] as f32 / 255.0;
        let dst_g = self.data[idx + 1] as f32 / 255.0;
        let dst_b = self.data[idx + 2] as f32 / 255.0;
        let dst_a = self.data[idx + 3] as f32 / 255.0;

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
                        let r = b.border_radius;
                        let x_start = b.x.max(0.0) as u32;
                        let y_start = b.y.max(0.0) as u32;
                        let x_end = (b.x + b.width).min(scene.width as f32) as u32;
                        let y_end = (b.y + b.height).min(scene.height as f32) as u32;

                        for py in y_start..y_end {
                            for px in x_start..x_end {
                                let mut inside = true;
                                if r > 0.0 {
                                    let lx = px as f32 - b.x;
                                    let ly = py as f32 - b.y;
                                    let in_tl = lx < r && ly < r && ((lx - r).powi(2) + (ly - r).powi(2) > r.powi(2));
                                    let in_tr = lx > b.width - r && ly < r && ((lx - (b.width - r)).powi(2) + (ly - r).powi(2) > r.powi(2));
                                    let in_bl = lx < r && ly > b.height - r && ((lx - r).powi(2) + (ly - (b.height - r)).powi(2) > r.powi(2));
                                    let in_br = lx > b.width - r && ly > b.height - r && ((lx - (b.width - r)).powi(2) + (ly - (b.height - r)).powi(2) > r.powi(2));
                                    if in_tl || in_tr || in_bl || in_br {
                                        inside = false;
                                    }
                                }
                                if inside {
                                    fb.set_pixel(px, py, color);
                                }
                            }
                        }
                    }
                }
                SceneNode::Text(t) => {
                    let mut cursor_x = t.x;
                    let baseline_y = t.y + t.font_size;

                    for ch in t.text.chars() {
                        let glyph = rasterize_character(ch, t.font_size);
                        let gx = (cursor_x + glyph.x_offset as f32).max(0.0) as u32;
                        let gy = (baseline_y - glyph.y_offset as f32 - glyph.height as f32).max(0.0) as u32;

                        for row in 0..glyph.height {
                            for col in 0..glyph.width {
                                let alpha_byte = glyph.bitmap[row * glyph.width + col];
                                if alpha_byte > 0 {
                                    let alpha = (alpha_byte as f32 / 255.0) * t.opacity * t.color.a;
                                    let mut col_val = t.color;
                                    col_val.a = alpha;
                                    fb.set_pixel(gx + col as u32, gy + row as u32, col_val);
                                }
                            }
                        }
                        cursor_x += (glyph.width as f32).max(t.font_size * 0.5) + 2.0;
                    }
                }
            }
        }

        fb
    }
}
