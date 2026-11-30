use crate::diagnostics::SourceSpan;

#[derive(Debug, Clone)]
pub struct ProjectFile {
    pub config: Option<ProjectConfig>,
    pub components: Vec<ComponentDef>,
    pub items: Vec<TimelineItem>,
}

#[derive(Debug, Clone)]
pub struct ProjectConfig {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub background: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct ComponentDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: BoxNode,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub enum TimelineItem {
    Box(BoxNode),
    Clip(ClipNode),
    Audio(AudioNode),
    Overlay(OverlayNode),
    Transition(TransitionNode),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScaleMode {
    #[default]
    Fit,
    Fill,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Add,
    Multiply,
    Screen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnchorKind {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    pub kind: AnchorKind,
    pub offset_x: f32,
    pub offset_y: f32,
}

#[derive(Debug, Clone)]
pub struct BoxNode {
    pub duration: Option<f64>,
    pub width: Option<DimVal>,
    pub height: Option<DimVal>,
    pub x: Option<DimVal>,
    pub y: Option<DimVal>,
    pub anchor: Option<Anchor>,
    pub direction: Option<String>,
    pub align_items: Option<String>,
    pub justify_content: Option<String>,
    pub gap: Option<f32>,
    pub padding: Option<f32>,
    pub background: Option<String>,
    pub radius: Option<f32>,
    pub opacity: Option<Expr>,
    pub blend: Option<BlendMode>,
    pub z_index: i32,
    pub children: Vec<NodeChild>,
    pub overlays: Vec<OverlayNode>,
    pub audio: Vec<AudioNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub enum NodeChild {
    Box(BoxNode),
    Text(TextNode),
    Clip(ClipNode),
}

#[derive(Debug, Clone)]
pub struct TextNode {
    pub content: String,
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: String,
    pub color: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct ClipNode {
    pub src: String,
    pub duration: Option<f64>,
    pub trim_start: Option<f64>,
    pub trim_end: Option<f64>,
    pub width: Option<DimVal>,
    pub height: Option<DimVal>,
    pub x: Option<DimVal>,
    pub y: Option<DimVal>,
    pub anchor: Option<Anchor>,
    pub scale_mode: Option<ScaleMode>,
    pub radius: Option<f32>,
    pub opacity: Option<Expr>,
    pub blend: Option<BlendMode>,
    pub z_index: i32,
    pub volume: Option<Expr>,
    pub muted: bool,
    pub fade_in: Option<f64>,
    pub fade_out: Option<f64>,
    pub overlays: Vec<OverlayNode>,
    pub audio: Vec<AudioNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct AudioNode {
    pub src: String,
    pub start: f64,
    pub duration: Option<f64>,
    pub trim_start: Option<f64>,
    pub trim_end: Option<f64>,
    pub volume: f32,
    pub volume_expr: Option<Expr>,
    pub muted: bool,
    pub fade_in: Option<f64>,
    pub fade_out: Option<f64>,
    pub pan: f32,
    pub loop_audio: bool,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub enum OverlayContent {
    Box(BoxNode),
    Clip(ClipNode),
}

#[derive(Debug, Clone)]
pub struct OverlayNode {
    pub at: f64,
    pub duration: f64,
    pub anchor: Option<Anchor>,
    pub content: OverlayContent,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct TransitionNode {
    pub name: String,
    pub duration: f64,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub enum DimVal {
    Px(f32),
    Percent(f32),
    Auto,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Num(f64),
    Spring { from: f64, to: f64, stiffness: f64, damping: f64 },
    Animate(Vec<Keyframe>),
}

#[derive(Debug, Clone)]
pub struct Keyframe {
    pub from_val: f64,
    pub to_val: f64,
    pub at_time: f64,
    pub duration: Option<f64>,
}
