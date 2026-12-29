#![forbid(unsafe_code)]

//! Motion model (scaffolding stubs).
//!
//! Covers the runtime-side pieces of `SPEC.md` §9: named keyframes, the
//! `animation` shorthand parser, presence phases for `enter`/`exit` blocks,
//! and scroll physics. The frame clock and value interpolation are
//! `TODO(impl)` and live in `maglev-engine`'s frame loop.

pub mod animation;
pub mod keyframes;
pub mod presence;
pub mod scroll;

pub use animation::{AnimationSpec, Iterations, parse_animation};
pub use keyframes::{KeyframeStop, Keyframes, KeyframesRegistry, MotionError};
pub use presence::{PresencePhase, PresenceState};
pub use scroll::{ScrollPhysics, decay_velocity};
