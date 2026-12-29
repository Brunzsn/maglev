use std::cell::Cell;
use std::rc::Rc;

/// Cleanup returned by an effect body; runs before each re-run and on stop.
pub type Cleanup = Box<dyn FnOnce()>;

/// Handle to a reactive effect (`maglev.core.effect`, SPEC §4.3).
///
/// Scaffolding: runs the body once at creation and tracks the stopped flag.
/// Dependency tracking, re-runs and cleanup execution are `TODO(impl)`.
pub struct Effect {
    stopped: Rc<Cell<bool>>,
}

impl Effect {
    /// Creates an effect. Effects MUST be synchronous (async handlers are
    /// allowed, async effects are not).
    pub fn new<F>(mut body: F) -> Self
    where
        F: FnMut() -> Option<Cleanup> + 'static,
    {
        // TODO(impl): wrap `body` in a tracked computation, keep its cleanup,
        // and schedule re-runs when tracked signals change.
        let _ = body();
        Self {
            stopped: Rc::new(Cell::new(false)),
        }
    }

    /// Stops the effect and runs pending cleanup (idempotent).
    pub fn stop(&self) {
        // TODO(impl): run stored cleanup once, unsubscribe from dependencies.
        self.stopped.set(true);
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.get()
    }
}

#[cfg(test)]
mod tests {
    use super::Effect;

    #[test]
    fn stop_is_idempotent() {
        let effect = Effect::new(|| None);
        assert!(!effect.is_stopped());
        effect.stop();
        effect.stop();
        assert!(effect.is_stopped());
    }
}
