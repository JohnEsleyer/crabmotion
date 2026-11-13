use crate::animation::springs::SpringSolver;
use crate::graph::{Color, ResolvedBox, ResolvedText, SceneGraph, SceneNode};
use crate::timeline::{ResolvedItem, ResolvedKind, TimelineIR};
use crabmotion_compiler::ast::{BoxNode, DimVal, Expr, NodeChild};

pub fn evaluate_scene(ir: &TimelineIR, time: f64) -> SceneGraph {
    let mut nodes = Vec::new();

    for item in &ir.items {
        if time >= item.start_time && time < item.end_time {
            let local_t = (time - item.start_time) as f32;
            let duration = (item.end_time - item.start_time) as f32;
            evaluate_item(item, local_t, duration, ir.width as f32, ir.height as f32, &mut nodes);
        }
    }

    SceneGraph {
        timestamp: time,
        width: ir.width,
        height: ir.height,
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
    out: &mut Vec<SceneNode>,
) {
    if let ResolvedKind::Box(b) = &item.kind {
        render_box(b, 0.0, 0.0, screen_w, screen_h, local_t, out);
    }
}

fn render_box(
    b: &BoxNode,
    parent_x: f32,
    parent_y: f32,
    parent_w: f32,
    parent_h: f32,
    local_t: f32,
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
                render_box(child_box, cx, cy, width, height, local_t, out);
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
}
