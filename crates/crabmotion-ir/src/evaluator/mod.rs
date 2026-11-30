use crate::animation::springs::SpringSolver;
use crate::graph::{Color, ResolvedBox, ResolvedText, ResolvedVideo, SceneGraph, SceneNode};
use crate::timeline::{ResolvedItem, ResolvedKind, TimelineIR};
use crabmotion_compiler::ast::{
    Anchor, AnchorKind, BlendMode, BoxNode, ClipNode, DimVal, Expr, NodeChild, OverlayContent,
    OverlayNode, ScaleMode,
};

pub fn eval_expr(expr: &Expr, local_t: f32) -> f32 {
    match expr {
        Expr::Num(n) => *n as f32,
        Expr::Spring {
            from,
            to,
            stiffness,
            damping,
        } => {
            let spring = SpringSolver::new(
                *from as f32,
                *to as f32,
                *stiffness as f32,
                *damping as f32,
            );
            spring.solve(local_t)
        }
        Expr::Animate(kfs) => {
            if kfs.is_empty() {
                return 1.0;
            }
            let t = local_t as f64;
            let mut val = kfs[0].from_val;
            for kf in kfs {
                if t < kf.at_time {
                    break;
                }
                if let Some(dur) = kf.duration {
                    if dur > 0.0 && t < kf.at_time + dur {
                        let p = ((t - kf.at_time) / dur).clamp(0.0, 1.0);
                        val = kf.from_val + (kf.to_val - kf.from_val) * p;
                        break;
                    }
                }
                val = kf.to_val;
            }
            val as f32
        }
    }
}

fn resolve_dim(val: &Option<DimVal>, parent_size: f32, default_size: f32) -> f32 {
    match val {
        Some(DimVal::Px(px)) => *px,
        Some(DimVal::Percent(p)) => parent_size * (*p / 100.0),
        _ => default_size,
    }
}

fn resolve_position(
    parent_x: f32,
    parent_y: f32,
    parent_w: f32,
    parent_h: f32,
    w: f32,
    h: f32,
    x: &Option<DimVal>,
    y: &Option<DimVal>,
    anchor: &Option<Anchor>,
    fallback_x: f32,
    fallback_y: f32,
) -> (f32, f32, bool) {
    let mut rx = fallback_x;
    let mut ry = fallback_y;
    let mut anchored = false;

    if let Some(a) = anchor {
        anchored = true;
        let (ax, ay) = match a.kind {
            AnchorKind::TopLeft => (a.offset_x, a.offset_y),
            AnchorKind::TopCenter => ((parent_w - w) * 0.5 + a.offset_x, a.offset_y),
            AnchorKind::TopRight => (parent_w - w - a.offset_x, a.offset_y),
            AnchorKind::CenterLeft => (a.offset_x, (parent_h - h) * 0.5 + a.offset_y),
            AnchorKind::Center => ((parent_w - w) * 0.5 + a.offset_x, (parent_h - h) * 0.5 + a.offset_y),
            AnchorKind::CenterRight => (parent_w - w - a.offset_x, (parent_h - h) * 0.5 + a.offset_y),
            AnchorKind::BottomLeft => (a.offset_x, parent_h - h - a.offset_y),
            AnchorKind::BottomCenter => ((parent_w - w) * 0.5 + a.offset_x, parent_h - h - a.offset_y),
            AnchorKind::BottomRight => (parent_w - w - a.offset_x, parent_h - h - a.offset_y),
        };
        rx = parent_x + ax;
        ry = parent_y + ay;
    }

    if let Some(dim_x) = x {
        anchored = true;
        rx = parent_x + match dim_x {
            DimVal::Px(px) => *px,
            DimVal::Percent(p) => parent_w * (*p / 100.0),
            DimVal::Auto => rx - parent_x,
        };
    }

    if let Some(dim_y) = y {
        anchored = true;
        ry = parent_y + match dim_y {
            DimVal::Px(px) => *px,
            DimVal::Percent(p) => parent_h * (*p / 100.0),
            DimVal::Auto => ry - parent_y,
        };
    }

    (rx, ry, anchored)
}

pub fn evaluate_scene(ir: &TimelineIR, time: f64) -> SceneGraph {
    let mut nodes = Vec::new();
    let mut item_opacity_mult = vec![1.0f32; ir.items.len()];

    for (idx, item) in ir.items.iter().enumerate() {
        if let ResolvedKind::Transition(tr) = &item.kind {
            if time >= item.start_time && time < item.end_time {
                let dur = item.end_time - item.start_time;
                if dur > 0.0 && tr.name == "cross_dissolve" {
                    let progress = ((time - item.start_time) / dur).clamp(0.0, 1.0) as f32;
                    if let Some((next_idx, _)) = ir
                        .items
                        .iter()
                        .enumerate()
                        .skip(idx + 1)
                        .find(|(_, it)| {
                            !matches!(it.kind, ResolvedKind::Transition(_) | ResolvedKind::Overlay(_))
                        })
                    {
                        item_opacity_mult[next_idx] *= progress;
                    }
                }
            }
        }
    }

    for (idx, item) in ir.items.iter().enumerate() {
        if time >= item.start_time && time < item.end_time {
            let local_t = (time - item.start_time) as f32;
            let duration = (item.end_time - item.start_time) as f32;
            evaluate_item(
                item,
                local_t,
                duration,
                ir.width as f32,
                ir.height as f32,
                item_opacity_mult[idx],
                &mut nodes,
            );
        }
    }

    SceneGraph {
        timestamp: time,
        width: ir.width,
        height: ir.height,
        fps: ir.fps,
        background: Color::from_hex(&ir.background),
        nodes,
    }
}

fn evaluate_item(
    item: &ResolvedItem,
    local_t: f32,
    _duration: f32,
    screen_w: f32,
    screen_h: f32,
    opacity_mult: f32,
    out: &mut Vec<SceneNode>,
) {
    match &item.kind {
        ResolvedKind::Box(b) => {
            render_box(b, 0.0, 0.0, screen_w, screen_h, local_t, opacity_mult, false, 0, out);
        }
        ResolvedKind::Clip(c) => {
            render_clip(c, 0.0, 0.0, screen_w, screen_h, local_t, opacity_mult, 0, out);
        }
        ResolvedKind::Overlay(ov) => {
            render_overlay(ov, 0.0, 0.0, screen_w, screen_h, local_t, opacity_mult, 10, out);
        }
        ResolvedKind::Transition(_) => {}
    }
}

fn render_overlay(
    ov: &OverlayNode,
    parent_x: f32,
    parent_y: f32,
    parent_w: f32,
    parent_h: f32,
    overlay_t: f32,
    opacity_mult: f32,
    base_z: i32,
    out: &mut Vec<SceneNode>,
) {
    match &ov.content {
        OverlayContent::Box(b) => {
            render_box(
                b,
                parent_x,
                parent_y,
                parent_w,
                parent_h,
                overlay_t,
                opacity_mult,
                true,
                base_z,
                out,
            );
        }
        OverlayContent::Clip(c) => {
            render_clip(
                c,
                parent_x,
                parent_y,
                parent_w,
                parent_h,
                overlay_t,
                opacity_mult,
                base_z,
                out,
            );
        }
    }
}

fn render_clip(
    c: &ClipNode,
    parent_x: f32,
    parent_y: f32,
    parent_w: f32,
    parent_h: f32,
    local_t: f32,
    opacity_mult: f32,
    base_z: i32,
    out: &mut Vec<SceneNode>,
) {
    let width = resolve_dim(&c.width, parent_w, parent_w);
    let height = resolve_dim(&c.height, parent_h, parent_h);
    let (rx, ry, _) = resolve_position(
        parent_x,
        parent_y,
        parent_w,
        parent_h,
        width,
        height,
        &c.x,
        &c.y,
        &c.anchor,
        parent_x,
        parent_y,
    );

    let clip_opacity = c
        .opacity
        .as_ref()
        .map(|e| eval_expr(e, local_t))
        .unwrap_or(1.0);
    let opacity = (clip_opacity * opacity_mult).clamp(0.0, 1.0);

    let mut source_time = c.trim_start.unwrap_or(0.0) + local_t as f64;
    if let Some(trim_end) = c.trim_end {
        source_time = source_time.min(trim_end);
    }

    let z_index = base_z + c.z_index;

    out.push(SceneNode::Video(ResolvedVideo {
        src: c.src.clone(),
        source_time,
        x: rx,
        y: ry,
        width,
        height,
        border_radius: c.radius.unwrap_or(0.0),
        opacity,
        scale_mode: c.scale_mode.unwrap_or(ScaleMode::Fit),
        blend_mode: c.blend.unwrap_or(BlendMode::Normal),
        z_index,
    }));

    for overlay in &c.overlays {
        if (local_t as f64) >= overlay.at && (local_t as f64) < (overlay.at + overlay.duration) {
            let overlay_t = local_t - overlay.at as f32;
            render_overlay(
                overlay,
                rx,
                ry,
                width,
                height,
                overlay_t,
                opacity,
                z_index + 1,
                out,
            );
        }
    }
}

fn render_box(
    b: &BoxNode,
    parent_x: f32,
    parent_y: f32,
    parent_w: f32,
    parent_h: f32,
    local_t: f32,
    opacity_mult: f32,
    force_anchored: bool,
    base_z: i32,
    out: &mut Vec<SceneNode>,
) {
    let width = resolve_dim(&b.width, parent_w, parent_w);
    let height = resolve_dim(&b.height, parent_h, parent_h);
    let (bx, by, self_anchored) = resolve_position(
        parent_x,
        parent_y,
        parent_w,
        parent_h,
        width,
        height,
        &b.x,
        &b.y,
        &b.anchor,
        parent_x,
        parent_y,
    );
    let anchored = force_anchored || self_anchored;

    let box_opacity = b
        .opacity
        .as_ref()
        .map(|e| eval_expr(e, local_t))
        .unwrap_or(1.0);
    let opacity = (box_opacity * opacity_mult).clamp(0.0, 1.0);
    let bg_color = b.background.as_deref().map(Color::from_hex);
    let z_index = base_z + b.z_index;

    out.push(SceneNode::Box(ResolvedBox {
        x: bx,
        y: by,
        width,
        height,
        background: bg_color,
        border_radius: b.radius.unwrap_or(0.0),
        opacity,
        blend_mode: b.blend.unwrap_or(BlendMode::Normal),
        z_index,
        anchored,
    }));

    let is_column = b.direction.as_deref().unwrap_or("column") == "column";
    let gap = b.gap.unwrap_or(0.0);
    let pad = b.padding.unwrap_or(0.0);
    let mut current_offset = pad;
    let inner_w = (width - pad * 2.0).max(0.0);
    let inner_h = (height - pad * 2.0).max(0.0);

    for child in &b.children {
        match child {
            NodeChild::Box(child_box) => {
                let cw = resolve_dim(&child_box.width, inner_w, inner_w);
                let ch = resolve_dim(&child_box.height, inner_h, 100.0);
                let (cx, cy) = if is_column {
                    (bx + pad, by + current_offset)
                } else {
                    (bx + current_offset, by + pad)
                };
                render_box(
                    child_box,
                    cx,
                    cy,
                    inner_w,
                    inner_h,
                    local_t,
                    opacity,
                    anchored || !is_column,
                    z_index,
                    out,
                );
                current_offset += gap + if is_column { ch } else { cw };
            }
            NodeChild::Clip(child_clip) => {
                let cw = resolve_dim(&child_clip.width, inner_w, inner_w);
                let ch = resolve_dim(&child_clip.height, inner_h, inner_h);
                let (cx, cy) = if is_column {
                    (bx + pad, by + current_offset)
                } else {
                    (bx + current_offset, by + pad)
                };
                render_clip(
                    child_clip,
                    cx,
                    cy,
                    inner_w,
                    inner_h,
                    local_t,
                    opacity,
                    z_index,
                    out,
                );
                current_offset += gap + if is_column { ch } else { cw };
            }
            NodeChild::Text(child_text) => {
                let (tx, ty) = if is_column {
                    (bx + pad.max(20.0), by + current_offset)
                } else {
                    (bx + current_offset, by + pad.max(20.0))
                };
                out.push(SceneNode::Text(ResolvedText {
                    x: tx,
                    y: ty,
                    text: child_text.content.clone(),
                    font_size: child_text.font_size,
                    color: Color::from_hex(&child_text.color),
                    opacity,
                    z_index,
                    anchored,
                }));
                current_offset += gap + child_text.font_size * 1.4;
            }
        }
    }

    for overlay in &b.overlays {
        if (local_t as f64) >= overlay.at && (local_t as f64) < (overlay.at + overlay.duration) {
            let overlay_t = local_t - overlay.at as f32;
            render_overlay(overlay, bx, by, width, height, overlay_t, opacity, z_index + 1, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crabmotion_compiler::parse_source;

    #[test]
    fn evaluates_audio_clips_and_video_compositing() {
        let src = r#"
            project {
                resolution: 1280x720
                fps: 30
                background: #10131c
            }
            audio "music.mp3" {
                start: 0s
                volume: animate(0.0 -> 0.5 at 0.0s .. 1.0s)
                fade_out: 1.0s
            }
            box {
                duration: 4.0s
                direction: row
                clip "left.mp4" {
                    width: 50%
                    height: 100%
                    scale: fill
                    volume: 0.8
                }
                clip "right.mp4" {
                    width: 50%
                    height: 100%
                    muted: true
                }
            }
            overlay at 1.0s for 2.0s {
                anchor: bottom_right(20px, 20px)
                clip "pip.mp4" {
                    width: 320px
                    height: 180px
                    radius: 12px
                    opacity: 0.9
                    blend: screen
                }
            }
        "#;

        let project = parse_source(src).expect("valid source");
        let ir = TimelineIR::from_project(&project);
        assert!((ir.total_duration - 4.0).abs() < 1e-6);
        assert_eq!(ir.audio_tracks.len(), 3); // left.mp4 + pip.mp4 + music.mp3; right.mp4 is muted

        let scene = evaluate_scene(&ir, 1.5);
        // Box + left.mp4 + right.mp4 + pip.mp4
        let videos: Vec<&ResolvedVideo> = scene
            .nodes
            .iter()
            .filter_map(|n| match n {
                SceneNode::Video(v) => Some(v),
                _ => None,
            })
            .collect();
        assert_eq!(videos.len(), 3);
        assert_eq!(videos[0].width, 640.0);
        assert_eq!(videos[1].x, 640.0);
        assert_eq!(videos[2].x, 1280.0 - 320.0 - 20.0);
        assert_eq!(videos[2].y, 720.0 - 180.0 - 20.0);
        assert_eq!(videos[2].blend_mode, BlendMode::Screen);
    }
}
