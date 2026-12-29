#![forbid(unsafe_code)]

//! Text shaping and font registry (scaffolding stubs).
//!
//! `TextLayout` is the pluggable shaping/line-breaking boundary required by
//! `SPEC.md` §6.2 / §8.8; `CosmicTextBackend` is the scaffolded default.

pub mod backend;
pub mod cosmic;
pub mod fonts;
pub mod style;

pub use backend::{Glyph, ShapedLine, ShapedText, TextLayout};
pub use cosmic::CosmicTextBackend;
pub use fonts::{FontError, FontRegistry};
pub use style::{FontStyle, TextStyle};
