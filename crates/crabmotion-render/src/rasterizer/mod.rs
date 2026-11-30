use crate::text_raster::rasterize_character;
use crabmotion_ir::graph::{BlendMode, Color, SceneGraph, SceneNode};

pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>, // RGBA8
}

fn apply_blend(src: f32, dst: f32, mode: BlendMode) -> f32 {
    match mode {
        BlendMode::Normal => src,
        BlendMode::Add => (dst + src).min(1.0),
        BlendMode::Multiply => dst * src,
        BlendMode::Screen => 1.0 - (1.0 - dst) * (1.0 - src),
    }
}

fn point_inside_rounded_rect(lx: f32, ly: f32, w: f32, h: f32, r: f32) -> bool {
    if r <= 0.0 {
        return true;
    }
    let r = r.min(w * 0.5).min(h * 0.5);
    let in_tl = lx < r && ly < r && ((lx - r).powi(2) + (ly - r).powi(2) > r.powi(2));
    let in_tr = lx > w - r && ly < r && ((lx - (w - r)).powi(2) + (ly - r).powi(2) > r.powi(2));
    let in_bl = lx < r && ly > h - r && ((lx - r).powi(2) + (ly - (h - r)).powi(2) > r.powi(2));
    let in_br =
        lx > w - r && ly > h - r && ((lx - (w - r)).powi(2) + (ly - (h - r)).powi(2) > r.powi(2));
    !(in_tl || in_tr || in_bl || in_br)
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
        self.set_pixel_blended(x, y, color, BlendMode::Normal);
    }

    #[inline]
    pub fn set_pixel_blended(&mut self, x: u32, y: u32, color: Color, blend: BlendMode) {
        if x >= self.width || y >= self.height {
            return;
        }
        let idx = ((y * self.width + x) * 4) as usize;

        let src_a = color.a;
        if src_a <= 0.0 {
            return;
        }
        let dst_r = self.data[idx] as f32 / 255.0;
        let dst_g = self.data[idx + 1] as f32 / 255.0;
        let dst_b = self.data[idx + 2] as f32 / 255.0;
        let dst_a = self.data[idx + 3] as f32 / 255.0;

        let br = apply_blend(color.r, dst_r, blend);
        let bg = apply_blend(color.g, dst_g, blend);
        let bb = apply_blend(color.b, dst_b, blend);

        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a > 0.0 {
            let out_r = (br * src_a + dst_r * dst_a * (1.0 - src_a)) / out_a;
            let out_g = (bg * src_a + dst_g * dst_a * (1.0 - src_a)) / out_a;
            let out_b = (bb * src_a + dst_b * dst_a * (1.0 - src_a)) / out_a;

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

    pub fn blit_rgba(
        &mut self,
        src: &[u8],
        src_w: u32,
        src_h: u32,
        dst_x: i32,
        dst_y: i32,
        opacity: f32,
        border_radius: f32,
        blend_mode: BlendMode,
    ) {
        let opacity = opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 || src_w == 0 || src_h == 0 {
            return;
        }
        if src.len() < (src_w as usize) * (src_h as usize) * 4 {
            return;
        }

        let x0 = dst_x.max(0) as u32;
        let y0 = dst_y.max(0) as u32;
        let x1 = ((dst_x as i64) + (src_w as i64))
            .min(self.width as i64)
            .max(0) as u32;
        let y1 = ((dst_y as i64) + (src_h as i64))
            .min(self.height as i64)
            .max(0) as u32;

        if x0 >= x1 || y0 >= y1 {
            return;
        }

        let src_x_off = (x0 as i64 - dst_x as i64) as u32;
        let src_y_off = (y0 as i64 - dst_y as i64) as u32;
        let w_f = src_w as f32;
        let h_f = src_h as f32;

        for py in y0..y1 {
            let sy = src_y_off + (py - y0);
            let dst_row = (py * self.width) as usize;
            let src_row = (sy * src_w) as usize;

            for px in x0..x1 {
                let sx = src_x_off + (px - x0);
                if border_radius > 0.0
                    && !point_inside_rounded_rect(sx as f32, sy as f32, w_f, h_f, border_radius)
                {
                    continue;
                }

                let s_idx = (src_row + sx as usize) * 4;
                let d_idx = (dst_row + px as usize) * 4;

                let raw_a = src[s_idx + 3];
                if raw_a == 0 {
                    continue;
                }

                if raw_a == 255 && opacity >= 0.999 && blend_mode == BlendMode::Normal {
                    self.data[d_idx] = src[s_idx];
                    self.data[d_idx + 1] = src[s_idx + 1];
                    self.data[d_idx + 2] = src[s_idx + 2];
                    self.data[d_idx + 3] = 255;
                } else {
                    let src_a = (raw_a as f32 / 255.0) * opacity;
                    let inv_a = 1.0 - src_a;
                    let dst_a = self.data[d_idx + 3] as f32 / 255.0;
                    let out_a = src_a + dst_a * inv_a;
                    if out_a > 0.0 {
                        let sr = src[s_idx] as f32 / 255.0;
                        let sg = src[s_idx + 1] as f32 / 255.0;
                        let sb = src[s_idx + 2] as f32 / 255.0;
                        let dr = self.data[d_idx] as f32 / 255.0;
                        let dg = self.data[d_idx + 1] as f32 / 255.0;
                        let db = self.data[d_idx + 2] as f32 / 255.0;

                        let br = apply_blend(sr, dr, blend_mode);
                        let bg = apply_blend(sg, dg, blend_mode);
                        let bb = apply_blend(sb, db, blend_mode);

                        let factor_dst = dst_a * inv_a;
                        self.data[d_idx] =
                            (((br * src_a + dr * factor_dst) / out_a).clamp(0.0, 1.0) * 255.0) as u8;
                        self.data[d_idx + 1] =
                            (((bg * src_a + dg * factor_dst) / out_a).clamp(0.0, 1.0) * 255.0) as u8;
                        self.data[d_idx + 2] =
                            (((bb * src_a + db * factor_dst) / out_a).clamp(0.0, 1.0) * 255.0) as u8;
                        self.data[d_idx + 3] = (out_a.clamp(0.0, 1.0) * 255.0) as u8;
                    }
                }
            }
        }
    }
}

pub struct Renderer {
    video_cache: crate::video::VideoCache,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            video_cache: crate::video::VideoCache::new(),
        }
    }

    pub fn clear_cache(&mut self) {
        self.video_cache.clear();
    }

    pub fn render(&mut self, scene: &SceneGraph) -> FrameBuffer {
        let mut fb = FrameBuffer::new(scene.width, scene.height);
        fb.clear(scene.background);

        let mut order: Vec<usize> = (0..scene.nodes.len()).collect();
        order.sort_by_key(|&idx| scene.nodes[idx].z_index());

        for idx in order {
            match &scene.nodes[idx] {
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
                                let lx = px as f32 - b.x;
                                let ly = py as f32 - b.y;
                                if point_inside_rounded_rect(lx, ly, b.width, b.height, r) {
                                    fb.set_pixel_blended(px, py, color, b.blend_mode);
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
                SceneNode::Video(v) => {
                    let target_w = v.width.round().max(1.0) as u32;
                    let target_h = v.height.round().max(1.0) as u32;
                    if let Some(frame_rgba) = self.video_cache.get_frame(
                        &v.src,
                        v.source_time,
                        target_w,
                        target_h,
                        scene.fps,
                        v.scale_mode,
                    ) {
                        fb.blit_rgba(
                            &frame_rgba,
                            target_w,
                            target_h,
                            v.x.round() as i32,
                            v.y.round() as i32,
                            v.opacity,
                            v.border_radius,
                            v.blend_mode,
                        );
                    }
                }
            }
        }

        fb
    }
}

pub struct SoftwareRenderer;

impl SoftwareRenderer {
    pub fn render(scene: &SceneGraph) -> FrameBuffer {
        let mut renderer = Renderer::new();
        renderer.render(scene)
    }
}
