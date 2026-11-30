pub mod animation;
pub mod evaluator;
pub mod graph;
pub mod timeline;

pub use animation::{curves::Easing, springs::SpringSolver};
pub use evaluator::evaluate_scene;
pub use graph::{BlendMode, Color, ResolvedBox, ResolvedText, ResolvedVideo, ScaleMode, SceneGraph, SceneNode};
pub use timeline::{ResolvedAudio, ResolvedItem, TimelineIR};
