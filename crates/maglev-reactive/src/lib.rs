#![forbid(unsafe_code)]

//! Maglev reactive runtime (scaffolding stubs).
//!
//! Mirrors the public `maglev.core` surface described in `SPEC.md` §4:
//! shallow copy-on-write signals, lazy auto-tracked derived values, synchronous
//! effects with cleanup, `untrack`, `batch`, and the batched flush scheduler.
//!
//! Nothing here knows about Levitas or about widgets; the engine and the
//! plugin adapter build on these types.

pub mod batch;
pub mod context;
pub mod derived;
pub mod effect;
pub mod scheduler;
pub mod signal;

pub use batch::{batch, batch_depth};
pub use derived::Derived;
pub use effect::{Cleanup, Effect};
pub use scheduler::Scheduler;
pub use signal::Signal;
