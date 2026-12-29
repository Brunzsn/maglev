/// Lifecycle of a widget with `enter` / `exit` style blocks (SPEC §9.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresencePhase {
    /// Mounted; the enter animation is running.
    Entering,
    /// Fully mounted, no animation pending.
    Present,
    /// Removed from the tree, kept alive while the exit animation runs.
    Exiting,
    /// Exit finished; the widget can be detached and destroyed.
    Removed,
}

/// Small state machine used by the engine to decide when a removed subtree is
/// finally detached (SPEC §9.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresenceState {
    phase: PresencePhase,
    elapsed_ms: u32,
}

impl Default for PresenceState {
    fn default() -> Self {
        Self::new()
    }
}

impl PresenceState {
    pub fn new() -> Self {
        Self {
            phase: PresencePhase::Entering,
            elapsed_ms: 0,
        }
    }

    pub fn phase(&self) -> PresencePhase {
        self.phase
    }

    pub fn elapsed_ms(&self) -> u32 {
        self.elapsed_ms
    }

    pub fn enter(&mut self) {
        self.phase = PresencePhase::Entering;
        self.elapsed_ms = 0;
    }

    /// Requests removal; the widget stays alive while `exit` animates.
    pub fn begin_exit(&mut self) {
        if self.phase != PresencePhase::Removed {
            self.phase = PresencePhase::Exiting;
            self.elapsed_ms = 0;
        }
    }

    /// Advances the phase clock by `dt_ms` and returns the resulting phase.
    pub fn advance(&mut self, dt_ms: u32, enter_ms: u32, exit_ms: u32) -> PresencePhase {
        self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms);
        match self.phase {
            PresencePhase::Entering if self.elapsed_ms >= enter_ms => {
                self.phase = PresencePhase::Present;
                self.elapsed_ms = 0;
            }
            PresencePhase::Exiting if self.elapsed_ms >= exit_ms => {
                self.phase = PresencePhase::Removed;
                self.elapsed_ms = 0;
            }
            _ => {}
        }
        self.phase
    }
}

#[cfg(test)]
mod tests {
    use super::{PresencePhase, PresenceState};

    #[test]
    fn enter_then_exit_phases() {
        let mut state = PresenceState::new();
        assert_eq!(state.phase(), PresencePhase::Entering);
        assert_eq!(state.advance(100, 150, 80), PresencePhase::Entering);
        assert_eq!(state.advance(60, 150, 80), PresencePhase::Present);

        state.begin_exit();
        assert_eq!(state.phase(), PresencePhase::Exiting);
        assert_eq!(state.advance(40, 150, 80), PresencePhase::Exiting);
        assert_eq!(state.advance(40, 150, 80), PresencePhase::Removed);
        assert_eq!(state.phase(), PresencePhase::Removed);
    }
}
