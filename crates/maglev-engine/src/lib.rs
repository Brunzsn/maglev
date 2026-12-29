#![forbid(unsafe_code)]

//! Runtime glue between the reactive graph, the window, and the frame loop
//! (scaffolding stubs). Mirrors `ARCHITECTURE.md` §3 and `SPEC.md` §4.5 / §5.

pub mod engine;
pub mod error;
pub mod frame;
pub mod window;

// Subsystem crates are re-exported through the engine facade.
pub use maglev_layout as layout;
pub use maglev_render as render;
pub use maglev_style as style;
pub use maglev_text as text;
pub use maglev_widgets as widgets;

pub use engine::Engine;
pub use error::{ErrorDisposition, ErrorInfo, ErrorOrigin, ErrorPolicy};
pub use frame::{FrameScheduler, Invalidation};
pub use window::WindowModel;
