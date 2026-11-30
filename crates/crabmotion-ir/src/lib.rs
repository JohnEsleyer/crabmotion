pub mod animation;
pub mod evaluator;
pub mod graph;
pub mod timeline;

pub use animation::{springs::SpringSolver, curves::Easing};
pub use evaluator::evaluate_scene;
pub use graph::{Color, ResolvedBox, ResolvedText, ResolvedVideo, SceneGraph, SceneNode};
pub use timeline::{ResolvedItem, TimelineIR};
