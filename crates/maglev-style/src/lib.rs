#![forbid(unsafe_code)]

//! Maglev styling model (scaffolding stubs).
//!
//! Implements the data model behind `SPEC.md` §8: snake_case style maps,
//! nested state/presence blocks, color values, transition wrappers, and theme
//! objects whose role properties are live token handles. Resolution against the
//! active theme and animation sampling are `TODO(impl)`.

pub mod color;
pub mod style;
pub mod theme;
pub mod transition;
pub mod value;

pub use color::Color;
pub use style::{BLOCK_KEYS, STATE_KEYS, StyleMap, StyleSheet, is_state_key, merge};
pub use theme::{COLOR_ROLES, Theme, ThemeValue, TokenHandle, define_theme};
pub use transition::{Easing, TransitionSpec, transition};
pub use value::StyleValue;
