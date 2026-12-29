/// What became dirty since the last frame (SPEC §4.5, §9.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Invalidation {
    pub style: bool,
    pub layout: bool,
    pub paint: bool,
    pub animation_tick: bool,
    pub requested: bool,
}

impl Invalidation {
    pub fn any(&self) -> bool {
        self.style || self.layout || self.paint || self.animation_tick || self.requested
    }

    pub fn merge(&mut self, other: Self) {
        self.style |= other.style;
        self.layout |= other.layout;
        self.paint |= other.paint;
        self.animation_tick |= other.animation_tick;
        self.requested |= other.requested;
    }
}

/// On-demand frame scheduler (SPEC §9.6): a frame is requested only when
/// something changed. Animations keep requesting frames until they settle, so
/// an idle window does no work.
#[derive(Debug, Clone, Default)]
pub struct FrameScheduler {
    pending: Invalidation,
}

impl FrameScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// A resolved style changed (state key, thunk result, theme swap).
    pub fn invalidate_style(&mut self) {
        self.pending.style = true;
        self.pending.paint = true;
        self.pending.requested = true;
    }

    /// A layout-affecting input changed (text, size, children).
    pub fn invalidate_layout(&mut self) {
        self.pending.layout = true;
        self.pending.paint = true;
        self.pending.requested = true;
    }

    /// Only paint changed (e.g. hover state of a non-layout property).
    pub fn invalidate_paint(&mut self) {
        self.pending.paint = true;
        self.pending.requested = true;
    }

    /// An active animation advanced this tick.
    pub fn tick_animation(&mut self) {
        self.pending.animation_tick = true;
        self.pending.paint = true;
        self.pending.requested = true;
    }

    pub fn pending(&self) -> Invalidation {
        self.pending
    }

    pub fn frame_requested(&self) -> bool {
        self.pending.requested
    }

    /// Called after a frame was rendered: returns what it covered and clears
    /// the pending flags.
    pub fn take_frame(&mut self) -> Invalidation {
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameScheduler, Invalidation};

    #[test]
    fn idle_scheduler_requests_no_frames() {
        let mut scheduler = FrameScheduler::new();
        assert!(!scheduler.frame_requested());
        assert_eq!(scheduler.take_frame(), Invalidation::default());
    }

    #[test]
    fn invalidation_merges_into_one_requested_frame() {
        let mut scheduler = FrameScheduler::new();
        scheduler.invalidate_style();
        scheduler.invalidate_layout();
        scheduler.tick_animation();
        let frame = scheduler.take_frame();
        assert!(
            frame.style && frame.layout && frame.paint && frame.animation_tick && frame.requested
        );
        assert!(!scheduler.frame_requested());
    }
}
