use fontdue::{Font, FontSettings};
use std::fs;
use std::sync::OnceLock;

static SYSTEM_FONT: OnceLock<Option<Font>> = OnceLock::new();

fn get_font() -> Option<&'static Font> {
    SYSTEM_FONT.get_or_init(|| {
        // Standard Linux & Unix system font paths (Pop!_OS, Ubuntu, Debian, Fedora, Arch)
        let candidate_paths = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        ];

        for path in candidate_paths {
            if let Ok(bytes) = fs::read(path) {
                if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                    return Some(font);
                }
            }
        }
        None
    }).as_ref()
}

pub struct RasterizedGlyph {
    pub width: usize,
    pub height: usize,
    pub bitmap: Vec<u8>,
    pub x_offset: i32,
    pub y_offset: i32,
}

pub fn rasterize_character(c: char, px_size: f32) -> RasterizedGlyph {
    if let Some(font) = get_font() {
        let (metrics, bitmap) = font.rasterize(c, px_size);
        return RasterizedGlyph {
            width: metrics.width,
            height: metrics.height,
            bitmap,
            x_offset: metrics.xmin,
            y_offset: metrics.ymin,
        };
    }

    // Built-in procedural 8x8 bitmap fallback (guaranteed never to fail)
    rasterize_fallback_glyph(c, px_size)
}

fn rasterize_fallback_glyph(c: char, px_size: f32) -> RasterizedGlyph {
    let scale = (px_size / 8.0).max(1.0) as usize;
    let glyph_bits = get_font_bits(c);

    let w = 8 * scale;
    let h = 8 * scale;
    let mut bitmap = vec![0u8; w * h];

    for row in 0..8 {
        let byte = glyph_bits[row];
        for col in 0..8 {
            if (byte >> (7 - col)) & 1 != 0 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        let px = col * scale + sx;
                        let py = row * scale + sy;
                        if px < w && py < h {
                            bitmap[py * w + px] = 255;
                        }
                    }
                }
            }
        }
    }

    RasterizedGlyph {
        width: w,
        height: h,
        bitmap,
        x_offset: 0,
        y_offset: 0,
    }
}

fn get_font_bits(c: char) -> [u8; 8] {
    match c {
        'A'..='Z' => [0x18, 0x24, 0x42, 0x7E, 0x42, 0x42, 0x42, 0x00],
        'a'..='z' => [0x00, 0x00, 0x3C, 0x02, 0x3E, 0x46, 0x3A, 0x00],
        '0'..='9' => [0x3C, 0x42, 0x46, 0x4A, 0x52, 0x62, 0x3C, 0x00],
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00],
        ':' => [0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x00, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00],
        '!' => [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00],
        _   => [0x7E, 0x42, 0x42, 0x42, 0x42, 0x42, 0x7E, 0x00],
    }
}
