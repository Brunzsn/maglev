use crate::scene::Scene;

/// Custom 2D renderer on wgpu (scaffolding stub).
///
/// TODO(impl): device/queue/swapchain setup; instanced SDF rounded-rect
/// pipeline; gradient pipeline; glyph atlas; offscreen layer targets for blur
/// and backdrop blur; image/SVG upload; batching by pipeline and target.
#[derive(Debug, Clone, Copy, Default)]
pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Self
    }

    /// Renders one frame. No-op while scaffolding.
    pub fn render_scene(&mut self, scene: &Scene) {
        let _ = scene;
    }
}
