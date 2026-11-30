use crabmotion_compiler::ast::{BoxNode, ClipNode, ProjectFile, TimelineItem, TransitionNode};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ResolvedItem {
    pub start_time: f64,
    pub end_time: f64,
    pub kind: ResolvedKind,
}

#[derive(Debug, Clone)]
pub enum ResolvedKind {
    Box(BoxNode),
    Clip(ClipNode),
    Transition(TransitionNode),
}

#[derive(Debug, Clone)]
pub struct TimelineIR {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub background: String,
    pub items: Vec<ResolvedItem>,
    pub total_duration: f64,
    pub base_dir: Option<PathBuf>,
}

fn resolve_asset_path(src: &str, base_dir: Option<&Path>) -> String {
    let p = Path::new(src);
    if p.is_absolute() {
        return src.to_string();
    }
    if let Some(dir) = base_dir {
        let joined = dir.join(p);
        if joined.exists() || !p.exists() {
            return joined.to_string_lossy().into_owned();
        }
    }
    src.to_string()
}

impl TimelineIR {
    pub fn from_project(project: &ProjectFile) -> Self {
        Self::from_project_with_base(project, None)
    }

    pub fn from_project_with_base(project: &ProjectFile, base_dir: Option<&Path>) -> Self {
        let (width, height, fps, background) = if let Some(cfg) = &project.config {
            (cfg.width, cfg.height, cfg.fps, cfg.background.clone())
        } else {
            (1920, 1080, 60.0, "#000000".to_string())
        };

        let mut items = Vec::new();
        let mut playhead = 0.0;

        for item in &project.items {
            match item {
                TimelineItem::Box(b) => {
                    let dur = b.duration.unwrap_or(3.0);
                    let start = playhead;
                    let end = start + dur;
                    playhead = end;
                    items.push(ResolvedItem {
                        start_time: start,
                        end_time: end,
                        kind: ResolvedKind::Box(b.clone()),
                    });
                }
                TimelineItem::Clip(c) => {
                    let dur = c.duration.or_else(|| {
                        if let (Some(s), Some(e)) = (c.trim_start, c.trim_end) {
                            Some((e - s).max(0.0))
                        } else {
                            None
                        }
                    }).unwrap_or(5.0);

                    let start = playhead;
                    let end = start + dur;
                    playhead = end;

                    let mut resolved_clip = c.clone();
                    resolved_clip.src = resolve_asset_path(&c.src, base_dir);

                    items.push(ResolvedItem {
                        start_time: start,
                        end_time: end,
                        kind: ResolvedKind::Clip(resolved_clip),
                    });
                }
                TimelineItem::Transition(t) => {
                    let overlap = t.duration;
                    playhead = (playhead - overlap).max(0.0);
                    items.push(ResolvedItem {
                        start_time: playhead,
                        end_time: playhead + overlap,
                        kind: ResolvedKind::Transition(t.clone()),
                    });
                }
                TimelineItem::Audio(_) => {}
            }
        }

        let total_duration = playhead;

        Self {
            width,
            height,
            fps,
            background,
            items,
            total_duration,
            base_dir: base_dir.map(Path::to_path_buf),
        }
    }
}
