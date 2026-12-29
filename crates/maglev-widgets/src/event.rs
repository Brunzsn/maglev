use crate::node::NodeId;

/// What a widget reports back to the event router.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResult {
    /// The widget did not use the event; bubbling continues.
    Ignored,
    /// The widget consumed the event.
    Handled,
}

/// Event kinds delivered to widgets; each maps to one `on_*` Levitas prop
/// (SPEC §7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WidgetEventKind {
    Click,
    DoubleClick,
    PointerDown,
    PointerUp,
    PointerMove,
    PointerEnter,
    PointerLeave,
    Wheel,
    KeyDown,
    KeyUp,
    Input,
    Change,
    Submit,
    Focus,
    Blur,
    ContextMenu,
    Drop,
    Scroll,
    Resize,
    Mount,
    Destroy,
}

impl WidgetEventKind {
    pub const ALL: [WidgetEventKind; 21] = [
        Self::Click,
        Self::DoubleClick,
        Self::PointerDown,
        Self::PointerUp,
        Self::PointerMove,
        Self::PointerEnter,
        Self::PointerLeave,
        Self::Wheel,
        Self::KeyDown,
        Self::KeyUp,
        Self::Input,
        Self::Change,
        Self::Submit,
        Self::Focus,
        Self::Blur,
        Self::ContextMenu,
        Self::Drop,
        Self::Scroll,
        Self::Resize,
        Self::Mount,
        Self::Destroy,
    ];

    /// Levitas event prop name (SPEC §7.3).
    pub fn prop_name(&self) -> &'static str {
        match self {
            Self::Click => "on_click",
            Self::DoubleClick => "on_double_click",
            Self::PointerDown => "on_pointer_down",
            Self::PointerUp => "on_pointer_up",
            Self::PointerMove => "on_pointer_move",
            Self::PointerEnter => "on_pointer_enter",
            Self::PointerLeave => "on_pointer_leave",
            Self::Wheel => "on_wheel",
            Self::KeyDown => "on_key_down",
            Self::KeyUp => "on_key_up",
            Self::Input => "on_input",
            Self::Change => "on_change",
            Self::Submit => "on_submit",
            Self::Focus => "on_focus",
            Self::Blur => "on_blur",
            Self::ContextMenu => "on_context_menu",
            Self::Drop => "on_drop",
            Self::Scroll => "on_scroll",
            Self::Resize => "on_resize",
            Self::Mount => "on_mount",
            Self::Destroy => "on_destroy",
        }
    }

    /// `kind` field of the Levitas event object (SPEC §7.2).
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::DoubleClick => "double_click",
            Self::PointerDown => "pointer_down",
            Self::PointerUp => "pointer_up",
            Self::PointerMove => "pointer_move",
            Self::PointerEnter => "pointer_enter",
            Self::PointerLeave => "pointer_leave",
            Self::Wheel => "wheel",
            Self::KeyDown => "key_down",
            Self::KeyUp => "key_up",
            Self::Input => "input",
            Self::Change => "change",
            Self::Submit => "submit",
            Self::Focus => "focus",
            Self::Blur => "blur",
            Self::ContextMenu => "context_menu",
            Self::Drop => "drop",
            Self::Scroll => "scroll",
            Self::Resize => "resize",
            Self::Mount => "mount",
            Self::Destroy => "destroy",
        }
    }

    /// Whether the event bubbles to ancestors by default (SPEC §7.1).
    pub fn bubbles_by_default(&self) -> bool {
        !matches!(
            self,
            Self::Mount
                | Self::Destroy
                | Self::Focus
                | Self::Blur
                | Self::PointerEnter
                | Self::PointerLeave
        )
    }
}

/// Event delivered to `Widget::event`; the payload (pointer coordinates, key,
/// modifiers, text) is added with the real event router (TODO(impl)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetEvent {
    pub kind: WidgetEventKind,
    pub target: NodeId,
    pub bubbles: bool,
}

impl WidgetEvent {
    pub fn new(kind: WidgetEventKind, target: NodeId) -> Self {
        Self {
            kind,
            target,
            bubbles: kind.bubbles_by_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{WidgetEvent, WidgetEventKind};

    #[test]
    fn every_kind_maps_to_an_on_prop() {
        for kind in WidgetEventKind::ALL {
            assert!(kind.prop_name().starts_with("on_"));
            assert!(!kind.kind_name().is_empty());
        }
        assert_eq!(WidgetEventKind::Click.prop_name(), "on_click");
        assert_eq!(WidgetEventKind::DoubleClick.kind_name(), "double_click");
        assert!(!WidgetEvent::new(WidgetEventKind::Mount, 1).bubbles);
        assert!(WidgetEvent::new(WidgetEventKind::Click, 1).bubbles);
    }
}
