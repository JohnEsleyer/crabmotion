use crabmotion_ir::graph::{SceneGraph, SceneNode};
use taffy::prelude::*;

pub fn compute_layout(scene: &mut SceneGraph) {
    let mut taffy: TaffyTree<()> = TaffyTree::new();

    let root_style = Style {
        size: Size {
            width: length(scene.width as f32),
            height: length(scene.height as f32),
        },
        flex_direction: FlexDirection::Column,
        justify_content: Some(JustifyContent::Center),
        align_items: Some(AlignItems::Center),
        ..Default::default()
    };

    let mut children_nodes = Vec::new();
    let mut scene_indices = Vec::new();
    for (idx, node) in scene.nodes.iter().enumerate() {
        let (w, h) = match node {
            SceneNode::Box(b) if !b.anchored => (b.width, b.height),
            SceneNode::Text(t) if !t.anchored => {
                (t.font_size * t.text.len() as f32 * 0.6, t.font_size * 1.3)
            }
            _ => continue,
        };

        let child_style = Style {
            size: Size {
                width: length(w),
                height: length(h),
            },
            margin: Rect {
                left: length(0.0),
                right: length(0.0),
                top: length(8.0),
                bottom: length(8.0),
            },
            ..Default::default()
        };

        if let Ok(child) = taffy.new_leaf(child_style) {
            children_nodes.push(child);
            scene_indices.push(idx);
        }
    }

    if !children_nodes.is_empty() {
        if let Ok(root) = taffy.new_with_children(root_style, &children_nodes) {
            if taffy.compute_layout(root, Size::MAX_CONTENT).is_ok() {
                for (i, child) in children_nodes.iter().enumerate() {
                    if let Ok(layout) = taffy.layout(*child) {
                        if let Some(target) = scene.nodes.get_mut(scene_indices[i]) {
                            match target {
                                SceneNode::Box(b) => {
                                    b.x = layout.location.x;
                                    b.y = layout.location.y;
                                }
                                SceneNode::Text(t) => {
                                    t.x = layout.location.x;
                                    t.y = layout.location.y;
                                }
                                SceneNode::Video(_) => {}
                            }
                        }
                    }
                }
            }
        }
    }
}
