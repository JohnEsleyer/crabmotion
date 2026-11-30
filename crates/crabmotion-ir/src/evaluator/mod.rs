use crate::animation::springs::SpringSolver;
use crate::graph::{Color, ResolvedBox, ResolvedText, ResolvedVideo, SceneGraph, SceneNode};
use crate::timeline::{ResolvedItem, ResolvedKind, TimelineIR};
use crabmotion_compiler::ast::{BoxNode, DimVal, Expr, NodeChild};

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
                        .find(|(_, it)| !matches!(it.kind, ResolvedKind::Transition(_)))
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
            render_box(b, 0.0, 0.0, screen_w, screen_h, local_t, opacity_mult, out);
        }
        ResolvedKind::Clip(c) => {
            let mut source_time = c.trim_start.unwrap_or(0.0) + local_t as f64;
            if let Some(trim_end) = c.trim_end {
                source_time = source_time.min(trim_end);
            }

            out.push(SceneNode::Video(ResolvedVideo {
                src: c.src.clone(),
                source_time,
                x: 0.0,
                y: 0.0,
                width: screen_w,
                height: screen_h,
                opacity: opacity_mult.clamp(0.0, 1.0),
            }));

            for overlay in &c.overlays {
                if (local_t as f64) >= overlay.at && (local_t as f64) < (overlay.at + overlay.duration) {
                    let overlay_t = local_t - overlay.at as f32;
                    render_box(
                        &overlay.content,
                        0.0,
                        0.0,
                        screen_w,
                        screen_h,
                        overlay_t,
                        opacity_mult,
                        out,
                    );
                }
            }
        }
        ResolvedKind::Transition(_) => {}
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
    out: &mut Vec<SceneNode>,
) {
    let width = match b.width {
        Some(DimVal::Px(px)) => px,
        Some(DimVal::Percent(p)) => parent_w * (p / 100.0),
        _ => parent_w,
    };

    let height = match b.height {
        Some(DimVal::Px(px)) => px,
        Some(DimVal::Percent(p)) => parent_h * (p / 100.0),
        _ => parent_h,
    };

    let mut opacity = 1.0f32;
    if let Some(expr) = &b.opacity {
        opacity = match expr {
            Expr::Num(n) => *n as f32,
            Expr::Spring { from, to, stiffness, damping } => {
                let spring = SpringSolver::new(*from as f32, *to as f32, *stiffness as f32, *damping as f32);
                spring.solve(local_t)
            }
            Expr::Animate(kfs) => {
                let mut val = 1.0f32;
                for kf in kfs {
                    if (local_t as f64) >= kf.at_time {
                        val = kf.to_val as f32;
                    }
                }
                val
            }
        };
    }
    opacity = (opacity * opacity_mult).clamp(0.0, 1.0);

    let bg_color = b.background.as_deref().map(Color::from_hex);

    out.push(SceneNode::Box(ResolvedBox {
        x: parent_x,
        y: parent_y,
        width,
        height,
        background: bg_color,
        border_radius: b.radius.unwrap_or(0.0),
        opacity,
    }));

    // Simple layout pass for children
    let is_column = b.direction.as_deref().unwrap_or("column") == "column";
    let gap = b.gap.unwrap_or(0.0);
    let mut current_offset = b.padding.unwrap_or(0.0);

    for child in &b.children {
        match child {
            NodeChild::Box(child_box) => {
                let (cx, cy) = if is_column {
                    (parent_x + b.padding.unwrap_or(0.0), parent_y + current_offset)
                } else {
                    (parent_x + current_offset, parent_y + b.padding.unwrap_or(0.0))
                };
                render_box(child_box, cx, cy, width, height, local_t, opacity, out);
                current_offset += gap + 100.0;
            }
            NodeChild::Text(child_text) => {
                let (tx, ty) = if is_column {
                    (parent_x + 20.0, parent_y + current_offset)
                } else {
                    (parent_x + current_offset, parent_y + 20.0)
                };
                out.push(SceneNode::Text(ResolvedText {
                    x: tx,
                    y: ty,
                    text: child_text.content.clone(),
                    font_size: child_text.font_size,
                    color: Color::from_hex(&child_text.color),
                    opacity,
                }));
                current_offset += gap + child_text.font_size * 1.4;
            }
        }
    }

    for overlay in &b.overlays {
        if (local_t as f64) >= overlay.at && (local_t as f64) < (overlay.at + overlay.duration) {
            let overlay_t = local_t - overlay.at as f32;
            render_box(&overlay.content, parent_x, parent_y, width, height, overlay_t, opacity, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crabmotion_compiler::parse_source;

    #[test]
    fn evaluates_trimmed_clip_and_crossfade() {
        let src = r#"
            project {
                resolution: 1280x720
                fps: 30
                background: #10131c
            }
            clip "shot-a.mp4" {
                trim: 2.0s .. 8.0s
            }
            transition cross_dissolve(duration: 1.0s)
            clip "shot-b.mp4" {
                duration: 4.0s
            }
        "#;
        let project = parse_source(src).expect("valid source");
        let ir = TimelineIR::from_project(&project);
        assert!((ir.total_duration - 9.0).abs() < 1e-6);

        let scene_start = evaluate_scene(&ir, 0.0);
        assert_eq!(scene_start.nodes.len(), 1);
        match &scene_start.nodes[0] {
            SceneNode::Video(v) => {
                assert!((v.source_time - 2.0).abs() < 1e-6);
                assert!((v.opacity - 1.0).abs() < 1e-6);
            }
            _ => panic!("expected video node"),
        }

        let scene_mid = evaluate_scene(&ir, 5.5);
        assert_eq!(scene_mid.nodes.len(), 2);
        match (&scene_mid.nodes[0], &scene_mid.nodes[1]) {
            (SceneNode::Video(a), SceneNode::Video(b)) => {
                assert!((a.source_time - 7.5).abs() < 1e-5);
                assert!((a.opacity - 1.0).abs() < 1e-5);
                assert!((b.source_time - 0.5).abs() < 1e-5);
                assert!((b.opacity - 0.5).abs() < 1e-5);
            }
            _ => panic!("expected two video nodes during cross_dissolve"),
        }
    }
}
