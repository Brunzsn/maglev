use std::cell::Cell;

thread_local! {
    static BATCH_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Runs `f` and coalesces every signal write inside it into one flush at the
/// end (`maglev.core.batch`, SPEC §4.4).
///
/// Scaffolding: tracks nesting depth only; the flush hooks are `TODO(impl)`.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    BATCH_DEPTH.with(|depth| depth.set(depth.get() + 1));
    let out = f();
    let remaining = BATCH_DEPTH.with(|depth| {
        let next = depth.get().saturating_sub(1);
        depth.set(next);
        next
    });
    if remaining == 0 {
        // TODO(impl): trigger the single deferred flush here.
    }
    out
}

/// Current batch nesting depth (0 outside `batch`).
pub fn batch_depth() -> u32 {
    BATCH_DEPTH.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::{batch, batch_depth};

    #[test]
    fn nests_and_returns_value() {
        assert_eq!(batch_depth(), 0);
        let out = batch(|| {
            assert_eq!(batch_depth(), 1);
            batch(|| {
                assert_eq!(batch_depth(), 2);
                20
            }) + 1
        });
        assert_eq!(out, 21);
        assert_eq!(batch_depth(), 0);
    }
}
