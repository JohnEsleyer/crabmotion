use crabmotion_compiler::ast::{
    AudioNode, BoxNode, ClipNode, Expr, NodeChild, OverlayContent, OverlayNode, ProjectFile,
    TimelineItem, TransitionNode,
};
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
    Overlay(OverlayNode),
    Transition(TransitionNode),
}

#[derive(Debug, Clone)]
pub struct ResolvedAudio {
    pub src: String,
    pub start_time: f64,
    pub end_time: f64,
    pub source_offset: f64,
    pub volume: Expr,
    pub muted: bool,
    pub fade_in: Option<f64>,
    pub fade_out: Option<f64>,
    pub transition_fade_in: Option<f64>,
    pub transition_fade_out: Option<f64>,
    pub pan: f32,
    pub loop_audio: bool,
    pub source_item_idx: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct TimelineIR {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub background: String,
    pub items: Vec<ResolvedItem>,
    pub audio_tracks: Vec<ResolvedAudio>,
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

fn resolve_clip_paths(clip: &mut ClipNode, base_dir: Option<&Path>) {
    clip.src = resolve_asset_path(&clip.src, base_dir);
    for a in &mut clip.audio {
        a.src = resolve_asset_path(&a.src, base_dir);
    }
    for ov in &mut clip.overlays {
        resolve_overlay_paths(ov, base_dir);
    }
}

fn resolve_box_paths(b: &mut BoxNode, base_dir: Option<&Path>) {
    for a in &mut b.audio {
        a.src = resolve_asset_path(&a.src, base_dir);
    }
    for ov in &mut b.overlays {
        resolve_overlay_paths(ov, base_dir);
    }
    for child in &mut b.children {
        match child {
            NodeChild::Box(cb) => resolve_box_paths(cb, base_dir),
            NodeChild::Clip(cc) => resolve_clip_paths(cc, base_dir),
            NodeChild::Text(_) => {}
        }
    }
}

fn resolve_overlay_paths(ov: &mut OverlayNode, base_dir: Option<&Path>) {
    match &mut ov.content {
        OverlayContent::Box(b) => resolve_box_paths(b, base_dir),
        OverlayContent::Clip(c) => resolve_clip_paths(c, base_dir),
    }
}

fn push_scoped_audio(
    a: &AudioNode,
    scope_start: f64,
    scope_dur: f64,
    out: &mut Vec<ResolvedAudio>,
) {
    let start_time = scope_start + a.start;
    let dur = a
        .duration
        .or_else(|| match (a.trim_start, a.trim_end) {
            (Some(s), Some(e)) => Some((e - s).max(0.0)),
            _ => None,
        })
        .unwrap_or_else(|| (scope_dur - a.start).max(0.0));
    let end_time = (start_time + dur).min(scope_start + scope_dur);

    if end_time > start_time && !a.muted {
        out.push(ResolvedAudio {
            src: a.src.clone(),
            start_time,
            end_time,
            source_offset: a.trim_start.unwrap_or(0.0),
            volume: a
                .volume_expr
                .clone()
                .unwrap_or_else(|| Expr::Num(a.volume as f64)),
            muted: a.muted,
            fade_in: a.fade_in,
            fade_out: a.fade_out,
            transition_fade_in: None,
            transition_fade_out: None,
            pan: a.pan,
            loop_audio: a.loop_audio,
            source_item_idx: None,
        });
    }
}

fn collect_box_audio(
    b: &BoxNode,
    scope_start: f64,
    scope_dur: f64,
    out: &mut Vec<ResolvedAudio>,
) {
    for a in &b.audio {
        push_scoped_audio(a, scope_start, scope_dur, out);
    }
    for child in &b.children {
        match child {
            NodeChild::Box(cb) => collect_box_audio(cb, scope_start, scope_dur, out),
            NodeChild::Clip(cc) => collect_clip_audio(cc, scope_start, scope_dur, None, out),
            NodeChild::Text(_) => {}
        }
    }
    for ov in &b.overlays {
        collect_overlay_audio(ov, scope_start, out);
    }
}

fn collect_clip_audio(
    c: &ClipNode,
    scope_start: f64,
    scope_dur: f64,
    item_idx: Option<usize>,
    out: &mut Vec<ResolvedAudio>,
) {
    if !c.muted && scope_dur > 0.0 {
        out.push(ResolvedAudio {
            src: c.src.clone(),
            start_time: scope_start,
            end_time: scope_start + scope_dur,
            source_offset: c.trim_start.unwrap_or(0.0),
            volume: c.volume.clone().unwrap_or(Expr::Num(1.0)),
            muted: c.muted,
            fade_in: c.fade_in,
            fade_out: c.fade_out,
            transition_fade_in: None,
            transition_fade_out: None,
            pan: 0.0,
            loop_audio: false,
            source_item_idx: item_idx,
        });
    }
    for a in &c.audio {
        push_scoped_audio(a, scope_start, scope_dur, out);
    }
    for ov in &c.overlays {
        collect_overlay_audio(ov, scope_start, out);
    }
}

fn collect_overlay_audio(ov: &OverlayNode, parent_start: f64, out: &mut Vec<ResolvedAudio>) {
    let ov_start = parent_start + ov.at;
    match &ov.content {
        OverlayContent::Box(b) => collect_box_audio(b, ov_start, ov.duration, out),
        OverlayContent::Clip(c) => collect_clip_audio(c, ov_start, ov.duration, None, out),
    }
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
        let mut audio_tracks = Vec::new();
        let mut global_audio_nodes: Vec<AudioNode> = Vec::new();
        let mut playhead = 0.0;
        let mut max_end = 0.0f64;

        for item in &project.items {
            match item {
                TimelineItem::Box(b) => {
                    let dur = b.duration.unwrap_or(3.0);
                    let start = playhead;
                    let end = start + dur;
                    playhead = end;
                    max_end = max_end.max(end);

                    let mut resolved_box = b.clone();
                    resolve_box_paths(&mut resolved_box, base_dir);
                    collect_box_audio(&resolved_box, start, dur, &mut audio_tracks);

                    items.push(ResolvedItem {
                        start_time: start,
                        end_time: end,
                        kind: ResolvedKind::Box(resolved_box),
                    });
                }
                TimelineItem::Clip(c) => {
                    let dur = c
                        .duration
                        .or_else(|| {
                            if let (Some(s), Some(e)) = (c.trim_start, c.trim_end) {
                                Some((e - s).max(0.0))
                            } else {
                                None
                            }
                        })
                        .unwrap_or(5.0);

                    let start = playhead;
                    let end = start + dur;
                    playhead = end;
                    max_end = max_end.max(end);

                    let mut resolved_clip = c.clone();
                    resolve_clip_paths(&mut resolved_clip, base_dir);
                    let item_idx = items.len();
                    collect_clip_audio(&resolved_clip, start, dur, Some(item_idx), &mut audio_tracks);

                    items.push(ResolvedItem {
                        start_time: start,
                        end_time: end,
                        kind: ResolvedKind::Clip(resolved_clip),
                    });
                }
                TimelineItem::Overlay(ov) => {
                    let start = ov.at;
                    let end = ov.at + ov.duration;
                    max_end = max_end.max(end);

                    let mut resolved_ov = ov.clone();
                    resolve_overlay_paths(&mut resolved_ov, base_dir);
                    collect_overlay_audio(&resolved_ov, 0.0, &mut audio_tracks);

                    items.push(ResolvedItem {
                        start_time: start,
                        end_time: end,
                        kind: ResolvedKind::Overlay(resolved_ov),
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
                TimelineItem::Audio(a) => {
                    let mut resolved_audio = a.clone();
                    resolved_audio.src = resolve_asset_path(&a.src, base_dir);
                    global_audio_nodes.push(resolved_audio);
                }
            }
        }

        // Apply cross_dissolve audio fades to adjacent primary items
        for (idx, item) in items.iter().enumerate() {
            if let ResolvedKind::Transition(tr) = &item.kind {
                if tr.name == "cross_dissolve" {
                    let tr_dur = (item.end_time - item.start_time).max(0.0);
                    if tr_dur > 0.0 {
                        if let Some(prev_idx) = items[..idx]
                            .iter()
                            .rposition(|it| !matches!(it.kind, ResolvedKind::Transition(_) | ResolvedKind::Overlay(_)))
                        {
                            for track in &mut audio_tracks {
                                if track.source_item_idx == Some(prev_idx) {
                                    track.transition_fade_out = Some(tr_dur);
                                }
                            }
                        }
                        if let Some(rel_next) = items[idx + 1..]
                            .iter()
                            .position(|it| !matches!(it.kind, ResolvedKind::Transition(_) | ResolvedKind::Overlay(_)))
                        {
                            let next_idx = idx + 1 + rel_next;
                            for track in &mut audio_tracks {
                                if track.source_item_idx == Some(next_idx) {
                                    track.transition_fade_in = Some(tr_dur);
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut total_duration = playhead.max(max_end);
        if total_duration <= 0.0 {
            for a in &global_audio_nodes {
                let dur = a
                    .duration
                    .or_else(|| match (a.trim_start, a.trim_end) {
                        (Some(s), Some(e)) => Some((e - s).max(0.0)),
                        _ => None,
                    })
                    .unwrap_or(5.0);
                total_duration = total_duration.max(a.start + dur);
            }
        }

        for a in global_audio_nodes {
            if a.muted {
                continue;
            }
            let end_time = a
                .duration
                .map(|d| a.start + d)
                .or_else(|| match (a.trim_start, a.trim_end) {
                    (Some(s), Some(e)) => Some(a.start + (e - s).max(0.0)),
                    _ => None,
                })
                .unwrap_or(total_duration)
                .min(total_duration);

            if end_time > a.start {
                audio_tracks.push(ResolvedAudio {
                    src: a.src,
                    start_time: a.start,
                    end_time,
                    source_offset: a.trim_start.unwrap_or(0.0),
                    volume: a
                        .volume_expr
                        .unwrap_or_else(|| Expr::Num(a.volume as f64)),
                    muted: a.muted,
                    fade_in: a.fade_in,
                    fade_out: a.fade_out,
                    transition_fade_in: None,
                    transition_fade_out: None,
                    pan: a.pan,
                    loop_audio: a.loop_audio,
                    source_item_idx: None,
                });
            }
        }

        Self {
            width,
            height,
            fps,
            background,
            items,
            audio_tracks,
            total_duration,
            base_dir: base_dir.map(Path::to_path_buf),
        }
    }
}
