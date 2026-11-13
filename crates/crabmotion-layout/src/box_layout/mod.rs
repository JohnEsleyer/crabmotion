use crabmotion_ir::graph::SceneGraph;

#[derive(Debug, Clone, Copy)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub fn compute_layout(scene: &mut SceneGraph) {
    // Layout normalization pass across the scene graph
    for node in &mut scene.nodes {
        match node {
            crabmotion_ir::graph::SceneNode::Box(b) => {
                b.x = b.x.clamp(0.0, scene.width as f32);
                b.y = b.y.clamp(0.0, scene.height as f32);
            }
            crabmotion_ir::graph::SceneNode::Text(t) => {
                t.x = t.x.clamp(0.0, scene.width as f32);
                t.y = t.y.clamp(0.0, scene.height as f32);
            }
        }
    }
}
