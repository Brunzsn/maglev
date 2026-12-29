use maglev_motion::ScrollPhysics;
use maglev_platform::{PlatformEvent, WindowCommand, WindowOptions};
use maglev_reactive::Scheduler;

use crate::error::{ErrorDisposition, ErrorInfo, ErrorPolicy};
use crate::frame::{FrameScheduler, Invalidation};
use crate::window::WindowModel;

/// Top-level engine state for one UI isolate (scaffolding stub).
///
/// Owns the reactive scheduler, the on-demand frame scheduler, the error
/// policy and the reactive window model. Mount tree, event routing, layout,
/// paint and the platform run loop are `TODO(impl)` (`ARCHITECTURE.md` §3).
pub struct Engine {
    reactive: Scheduler,
    frames: FrameScheduler,
    errors: ErrorPolicy,
    window: Option<WindowModel>,
    scroll: ScrollPhysics,
    mounted: bool,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            reactive: Scheduler::new(),
            frames: FrameScheduler::new(),
            errors: ErrorPolicy::new(),
            window: None,
            scroll: ScrollPhysics::default(),
            mounted: false,
        }
    }

    pub fn reactive(&self) -> &Scheduler {
        &self.reactive
    }

    pub fn reactive_mut(&mut self) -> &mut Scheduler {
        &mut self.reactive
    }

    pub fn frames(&self) -> &FrameScheduler {
        &self.frames
    }

    pub fn errors(&self) -> &ErrorPolicy {
        &self.errors
    }

    pub fn errors_mut(&mut self) -> &mut ErrorPolicy {
        &mut self.errors
    }

    pub fn window(&self) -> Option<&WindowModel> {
        self.window.as_ref()
    }

    pub fn window_mut(&mut self) -> Option<&mut WindowModel> {
        self.window.as_mut()
    }

    pub fn scroll_physics(&self) -> &ScrollPhysics {
        &self.scroll
    }

    pub fn is_mounted(&self) -> bool {
        self.mounted
    }

    /// Creates the window model for `core.run` (SPEC §5.2).
    pub fn attach_window(&mut self, options: WindowOptions) {
        self.window = Some(WindowModel::new(options));
        self.frames.invalidate_layout();
    }

    /// Mounts the root widget tree.
    /// TODO(impl): build the widget tree, register reactive bindings, run
    /// `on_mount` hooks bottom-up, perform the first layout/paint.
    pub fn mount(&mut self) {
        self.mounted = true;
        self.frames.invalidate_layout();
    }

    /// Unmounts the tree.
    /// TODO(impl): run `on_destroy` hooks, dispose bindings and effects.
    pub fn unmount(&mut self) {
        self.mounted = false;
    }

    /// Routes one platform event (TODO(impl): hit-test, dispatch to handlers,
    /// bubble, flush reactive work, invalidate accordingly) and returns window
    /// commands produced while handling it.
    pub fn dispatch_platform_event(&mut self, event: PlatformEvent) -> Vec<WindowCommand> {
        match event {
            PlatformEvent::RedrawRequested => self.frames.invalidate_paint(),
            PlatformEvent::CloseRequested | PlatformEvent::Closed => {}
            _ => {
                // TODO(impl): route input events to the widget tree.
            }
        }
        Vec::new()
    }

    /// One engine tick: flush dirty reactive work, translate it into frame
    /// invalidation, and return the invalidated frame (empty if idle).
    pub fn tick(&mut self) -> Invalidation {
        if self.reactive.flush() {
            self.frames.invalidate_style();
        }
        self.frames.take_frame()
    }

    /// Reports an uncaught error: observers run, then the disposition is
    /// always `HardAbort` (SPEC §5.4).
    pub fn report_error(&mut self, info: &ErrorInfo) -> ErrorDisposition {
        self.errors.report(info)
    }
}

#[cfg(test)]
mod tests {
    use super::Engine;
    use crate::error::{ErrorDisposition, ErrorInfo, ErrorOrigin};
    use crate::frame::Invalidation;
    use maglev_platform::WindowOptions;

    #[test]
    fn dirty_reactive_work_invalidates_one_frame() {
        let mut engine = Engine::new();
        engine.attach_window(WindowOptions::default());
        engine.mount();
        let _first = engine.tick();
        assert!(!engine.tick().any(), "idle engine must not request frames");

        engine.reactive_mut().mark_dirty();
        let frame = engine.tick();
        assert_eq!(
            frame,
            Invalidation {
                style: true,
                layout: false,
                paint: true,
                animation_tick: false,
                requested: true,
            }
        );
        assert_eq!(engine.tick(), Invalidation::default());
    }

    #[test]
    fn error_reporting_is_hard_abort() {
        let mut engine = Engine::new();
        let info = ErrorInfo::new("host", "boom", ErrorOrigin::Mount);
        assert_eq!(engine.report_error(&info), ErrorDisposition::HardAbort);
    }
}
