#![forbid(unsafe_code)]

//! Widget layer (scaffolding stubs).
//!
//! Defines the public Rust `Widget` extension point (SPEC §11), the primitive
//! node model (SPEC §6), event kinds + handler prop names (SPEC §7.3) and the
//! focus state behind `:focus` / `:focus_visible` (SPEC §8.3).

pub mod event;
pub mod focus;
pub mod node;
pub mod widget;

pub use event::{EventResult, WidgetEvent, WidgetEventKind};
pub use focus::FocusState;
pub use node::{NodeId, Primitive, WidgetNode};
pub use widget::{EventCtx, MeasureCtx, PaintCtx, Widget};
