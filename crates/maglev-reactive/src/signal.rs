use std::cell::RefCell;
use std::rc::Rc;

/// A shallow, writable reactive value (`maglev.core.state`, SPEC §4.1).
///
/// Scaffolding: storage, `get`, `set` and `update` work. Marking dependent
/// bindings/effects dirty on write is `TODO(impl)` and belongs to the tracking
/// graph wired up later.
pub struct Signal<T> {
    value: Rc<RefCell<T>>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            value: Rc::clone(&self.value),
        }
    }
}

impl<T> Signal<T> {
    /// Creates a signal holding `initial`.
    pub fn new(initial: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(initial)),
        }
    }

    /// Reads the current value (requires `T: Clone`; values are COW handles).
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.value.borrow().clone()
    }

    /// Replaces the value. TODO(impl): mark subscribers dirty; never runs a
    /// flush synchronously (flush happens at the end of the current callback).
    pub fn set(&self, next: T) {
        *self.value.borrow_mut() = next;
    }

    /// Applies `f` to the current value and stores the result; returns the new
    /// value (the runtime counterpart of the `update` method).
    pub fn update<F>(&self, f: F) -> T
    where
        T: Clone,
        F: FnOnce(T) -> T,
    {
        let next = f(self.get());
        self.set(next.clone());
        next
    }

    /// Number of live handles sharing this signal (signals are Rc handles).
    pub fn strong_count(&self) -> usize {
        Rc::strong_count(&self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::Signal;

    #[test]
    fn get_set_update() {
        let count = Signal::new(0_i64);
        assert_eq!(count.get(), 0);
        count.set(5);
        assert_eq!(count.get(), 5);
        assert_eq!(count.update(|n| n + 1), 6);
        assert_eq!(count.get(), 6);
    }

    #[test]
    fn clones_share_one_value() {
        let a = Signal::new(1_u32);
        let b = a.clone();
        b.set(2);
        assert_eq!(a.get(), 2);
        assert_eq!(a.strong_count(), 2);
    }
}
