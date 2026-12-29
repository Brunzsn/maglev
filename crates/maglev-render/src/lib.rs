#![forbid(unsafe_code)]

//! 2D renderer and scene model (scaffolding stubs).
//!
//! `maglev-render` owns everything that turns the resolved widget tree into
//! pixels: the `Scene` display list (SPEC §8.4 / §9), the custom wgpu renderer
//! (TODO(impl)) and the headless snapshot harness (SPEC §13).

pub mod headless;
pub mod renderer;
pub mod scene;

pub use headless::{HeadlessHarness, Snapshot, scene_json};
pub use renderer::Renderer;
pub use scene::{
    DrawOp, GradientDirection, ImageFit, ImageSource, Layer, RectF, RoundedClip, Scene, Transform,
};
