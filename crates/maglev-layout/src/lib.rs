#![forbid(unsafe_code)]

//! Layout model (scaffolding stubs).
//!
//! `maglev-layout` owns the layout half of the CSS box model described in
//! `SPEC.md` §6.1 / §8.4. The plan is a thin projection of resolved style maps
//! onto taffy; this crate currently provides the types and an empty pass.

pub mod engine;
pub mod style;
pub mod tree;

pub use engine::compute;
pub use style::{Dimension, Display, Edges, FlexDirection, LayoutStyle, from_style_map};
pub use tree::{LayoutNode, LayoutTree, Measure, MeasureKey, NodeId, Rect, Size};
