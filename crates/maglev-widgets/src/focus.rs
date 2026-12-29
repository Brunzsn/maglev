use crate::node::NodeId;

/// Keyboard focus and focus-visible tracking for the mounted tree; drives the
/// `:focus` / `:focus_visible` state keys (SPEC §8.3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FocusState {
    focused: Option<NodeId>,
    focus_visible: bool,
}

impl FocusState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn focused(&self) -> Option<NodeId> {
        self.focused
    }

    pub fn is_focus_visible(&self) -> bool {
        self.focus_visible
    }

    /// Focuses `node`; `visible` is true when focus came from keyboard navigation.
    pub fn focus(&mut self, node: NodeId, visible: bool) {
        self.focused = Some(node);
        self.focus_visible = visible;
    }

    pub fn blur(&mut self) {
        self.focused = None;
        self.focus_visible = false;
    }
}

#[cfg(test)]
mod tests {
    use super::FocusState;

    #[test]
    fn focus_and_focus_visible() {
        let mut focus = FocusState::new();
        assert_eq!(focus.focused(), None);
        focus.focus(7, true);
        assert_eq!(focus.focused(), Some(7));
        assert!(focus.is_focus_visible());
        focus.blur();
        assert_eq!(focus.focused(), None);
        assert!(!focus.is_focus_visible());
    }
}
