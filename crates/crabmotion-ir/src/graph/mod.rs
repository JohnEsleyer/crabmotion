pub use crabmotion_compiler::ast::{BlendMode, ScaleMode};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
            Self::new(r, g, b, 1.0)
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255) as f32 / 255.0;
            Self::new(r, g, b, a)
        } else {
            Self::new(0.0, 0.0, 0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub background: Option<Color>,
    pub border_radius: f32,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub z_index: i32,
    pub anchored: bool,
}

#[derive(Debug, Clone)]
pub struct ResolvedText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub font_size: f32,
    pub color: Color,
    pub opacity: f32,
    pub z_index: i32,
    pub anchored: bool,
}

#[derive(Debug, Clone)]
pub struct ResolvedVideo {
    pub src: String,
    pub source_time: f64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub border_radius: f32,
    pub opacity: f32,
    pub scale_mode: ScaleMode,
    pub blend_mode: BlendMode,
    pub z_index: i32,
}

#[derive(Debug, Clone)]
pub enum SceneNode {
    Box(ResolvedBox),
    Text(ResolvedText),
    Video(ResolvedVideo),
}

impl SceneNode {
    pub fn z_index(&self) -> i32 {
        match self {
            SceneNode::Box(b) => b.z_index,
            SceneNode::Text(t) => t.z_index,
            SceneNode::Video(v) => v.z_index,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SceneGraph {
    pub timestamp: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub background: Color,
    pub nodes: Vec<SceneNode>,
}
