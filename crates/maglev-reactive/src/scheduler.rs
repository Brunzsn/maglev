/// Batched flush scheduler (SPEC §4.5). Owned by the engine for one UI
/// isolate; the plugin adapter calls `flush` at the end of each callback and
/// whenever the host event loop hook runs.
///
/// Scaffolding: dirty-flag bookkeeping only. Running effects in dependency
/// order and patching bindings is `TODO(impl)`.
#[derive(Debug, Default)]
pub struct Scheduler {
    dirty: bool,
    pending_effects: usize,
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks that some signal changed and a flush is required.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Queues one effect re-run for the next flush.
    pub fn schedule_effect(&mut self) {
        self.pending_effects += 1;
        self.dirty = true;
    }

    pub fn pending_effects(&self) -> usize {
        self.pending_effects
    }

    /// Flushes dirty effects and bindings once. Returns `true` if any work ran.
    pub fn flush(&mut self) -> bool {
        if !self.dirty && self.pending_effects == 0 {
            return false;
        }
        // TODO(impl): run pending effects (cleanup -> body), then re-evaluate
        // dirty bindings and report changed props to the engine.
        self.dirty = false;
        self.pending_effects = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Scheduler;

    #[test]
    fn flush_only_when_dirty() {
        let mut scheduler = Scheduler::new();
        assert!(!scheduler.flush());
        scheduler.mark_dirty();
        scheduler.schedule_effect();
        assert!(scheduler.is_dirty());
        assert_eq!(scheduler.pending_effects(), 1);
        assert!(scheduler.flush());
        assert!(!scheduler.is_dirty());
        assert_eq!(scheduler.pending_effects(), 0);
        assert!(!scheduler.flush());
    }
}
