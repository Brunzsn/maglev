use maglev_layout::{Measure, Rect, Size};
use maglev_render::Scene;

use crate::event::{EventResult, WidgetEvent};
use crate::focus::FocusState;

/// Context passed to `Widget::measure` (leaf content measurement: text, images).
pub struct MeasureCtx<'a> {
    pub measure: &'a dyn Measure,
}

/// Context passed to `Widget::paint`.
pub struct PaintCtx<'a> {
    pub scene: &'a mut Scene,
    pub clock_ms: u64,
}

/// Context passed to `Widget::event`.
pub struct EventCtx<'a> {
    pub focus: &'a mut FocusState,
}

/// Public Rust widget extension point (SPEC §11).
///
/// Every built-in primitive implements this trait; third-party native widgets
/// implement it in external crates. Default methods keep the scaffold usable
/// for simple leaves.
pub trait Widget {
    /// Measures content size given constraints (leaf widgets).
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, constraints: Size) -> Size {
        let _ = ctx;
        constraints
    }

    /// Paints into the frame scene within `bounds`.
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, bounds: Rect) {
        let _ = (ctx, bounds);
    }

    /// Handles an event and reports whether it was consumed.
    fn event(&mut self, ctx: &mut EventCtx<'_>, event: &WidgetEvent) -> EventResult {
        let _ = (ctx, event);
        EventResult::Ignored
    }

    /// Whether the widget can take keyboard focus.
    fn focusable(&self) -> bool {
        false
    }
}

/// Minimal reference widget used by tests to keep the trait object-safe.
#[derive(Debug, Default)]
pub struct EmptyWidget;

impl Widget for EmptyWidget {}

#[cfg(test)]
mod tests {
    use super::{EmptyWidget, EventCtx, MeasureCtx, Widget};
    use crate::event::{EventResult, WidgetEvent, WidgetEventKind};
    use crate::focus::FocusState;
    use maglev_layout::{Measure, MeasureKey, Size};

    struct Zero;
    impl Measure for Zero {
        fn measure(&self, _key: MeasureKey, _available: Size) -> Size {
            Size::ZERO
        }
    }

    #[test]
    fn widget_trait_is_object_safe() {
        let mut widget: Box<dyn Widget> = Box::new(EmptyWidget);
        let zero = Zero;
        let mut measure_ctx = MeasureCtx { measure: &zero };
        assert_eq!(
            widget.measure(&mut measure_ctx, Size::new(10.0, 5.0)),
            Size::new(10.0, 5.0)
        );
        let mut focus = FocusState::new();
        let mut event_ctx = EventCtx { focus: &mut focus };
        let event = WidgetEvent::new(WidgetEventKind::Click, 1);
        assert_eq!(widget.event(&mut event_ctx, &event), EventResult::Ignored);
        assert!(!widget.focusable());
    }
}
