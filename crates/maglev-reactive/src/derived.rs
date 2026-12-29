/// A lazy, memoized, auto-tracked read-only value (`maglev.core.derived`,
/// SPEC §4.2).
///
/// Scaffolding: evaluates `compute` on every `get`. Caching, dependency
/// tracking and invalidation are `TODO(impl)`.
pub struct Derived<T> {
    compute: Box<dyn Fn() -> T>,
}

impl<T> Derived<T> {
    pub fn new(compute: impl Fn() -> T + 'static) -> Self {
        Self {
            compute: Box::new(compute),
        }
    }

    /// Reads the derived value (TODO(impl): return the cached value when
    /// dependencies are unchanged, recompute lazily otherwise).
    pub fn get(&self) -> T {
        (self.compute)()
    }
}

#[cfg(test)]
mod tests {
    use super::Derived;
    use crate::Signal;

    #[test]
    fn evaluates_compute() {
        let count = Signal::new(2_i64);
        let double = Derived::new({
            let count = count.clone();
            move || count.get() * 2
        });
        assert_eq!(double.get(), 4);
        count.set(5);
        assert_eq!(double.get(), 10);
    }
}
