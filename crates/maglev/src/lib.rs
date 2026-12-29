#![forbid(unsafe_code)]

//! Maglev - Levitas plugin crate (scaffolding stubs).
//!
//! Built as `maglev.dll` (cdylib) and loaded by Levitas as the package
//! `maglev`. It is the only crate that knows about Levitas: a thin adapter over
//! the pure-Rust engine crates.
//!
//! Planned package surface (`SPEC.md` §2):
//! - `maglev.core` (native): exported here via `export_module!` (plugin ABI v2);
//!   every export declares its parameter names in parentheses, which are the
//!   keyword names Levitas binds at call sites (e.g. `state(initial: 0)`,
//!   `run(win: w, root: tree)`);
//! - `maglev.ui` (native): manifest in [`ui_module`]; cannot be registered on the
//!   current single-module ABI until Levitas supports multi-module packages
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
        // Parameter names in parentheses are the Levitas keyword-argument names
        // (ABI v2, SPEC §6.3); each list matches the arity maximum.
        "state" => arity::exact(1) => api_state(initial),
        "derived" => arity::exact(1) => api_derived(compute),
        "effect" => arity::exact(1) => api_effect(run),
        "untrack" => arity::exact(1) => api_untrack(compute),
        "batch" => arity::exact(1) => api_batch(work),
        "window" => arity::exact(1) => api_window(options),
        "run" => arity::exact(2) => api_run(win, root),
        "set_error_hook" => arity::exact(1) => api_set_error_hook(hook),
        "bridge_channel" => arity::exact(2) => api_bridge_channel(channel, handler),
        "register_hotkey" => arity::exact(2) => api_register_hotkey(accelerator, handler),
    },
    host_types = [signal_type],
}
