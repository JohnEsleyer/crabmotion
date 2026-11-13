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
    Transition(TransitionNode),
}

#[derive(Debug, Clone)]
pub struct BoxNode {
    pub duration: Option<f64>,
    pub width: Option<DimVal>,
    pub height: Option<DimVal>,
    pub direction: Option<String>,
    pub align_items: Option<String>,
    pub justify_content: Option<String>,
    pub gap: Option<f32>,
    pub padding: Option<f32>,
    pub background: Option<String>,
    pub radius: Option<f32>,
    pub opacity: Option<Expr>,
    pub children: Vec<NodeChild>,
    pub overlays: Vec<OverlayNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub enum NodeChild {
    Box(BoxNode),
    Text(TextNode),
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
    pub overlays: Vec<OverlayNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct AudioNode {
    pub src: String,
    pub start: f64,
    pub volume: f32,
    pub fade_in: Option<f64>,
    pub fade_out: Option<f64>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct OverlayNode {
    pub at: f64,
    pub duration: f64,
    pub content: BoxNode,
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
