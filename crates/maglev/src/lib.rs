#![forbid(unsafe_code)]

//! Maglev - Levitas plugin crate (scaffolding stubs).
//!
//! Built as `maglev.dll` (cdylib) and loaded by Levitas as the package
//! `maglev`. It is the only crate that knows about Levitas: a thin adapter over
//! the pure-Rust engine crates.
//!
//! Planned package surface (`SPEC.md` §2):
//! - `maglev.core` (native): exported here via `export_module!`;
//! - `maglev.ui` (native): manifest in [`ui_module`]; cannot be registered on the
//!   current v1 ABI until Levitas supports multi-module packages
//!   (`LEVITAS_CHANGES.md` §1);
//! - `maglev.component` (Levitas source): `lv/maglev/component/`.
//!
//! Working stub: `state(initial)` returns a real `signal` host value with
//! `get` / `set` / `update`. Every other export returns a clear scaffolding
//! error (kind `"host"`).

mod core_module;
pub mod ui_module;

pub use core_module::Signal;

// Engine crates are re-exported for Rust embedders and tests; the adapter itself
// uses them once the runtime lands.
pub use maglev_engine as engine;
pub use maglev_reactive as reactive;
pub use maglev_style as style;

use core_module::{
    api_batch, api_bridge_channel, api_derived, api_effect, api_register_hotkey, api_run,
    api_set_error_hook, api_state, api_untrack, api_window, signal_type,
};
use levitas_plugin::{arity, export_module};

export_module! {
    name = "maglev.core",
    functions = {
        "state" => arity::exact(1) => api_state,
        "derived" => arity::exact(1) => api_derived,
        "effect" => arity::exact(1) => api_effect,
        "untrack" => arity::exact(1) => api_untrack,
        "batch" => arity::exact(1) => api_batch,
        "window" => arity::exact(1) => api_window,
        "run" => arity::exact(2) => api_run,
        "set_error_hook" => arity::exact(1) => api_set_error_hook,
        "bridge_channel" => arity::exact(2) => api_bridge_channel,
        "register_hotkey" => arity::exact(2) => api_register_hotkey,
    },
    host_types = [signal_type],
}
