//! Manifest of the native `maglev.ui` module (SPEC §6 - §9).
//!
//! The v2 plugin ABI exports exactly one module per library
//! (`export_module!` generates the single `lv_plugin_entry_v2` symbol for
//! `maglev.core`). The `maglev.ui` module is therefore declared here as data
//! until Levitas supports multi-module / package libraries
//! (`LEVITAS_CHANGES.md` §1). When that lands, these entries become the real
//! `NativeModule` registration, each function declaring its parameter names
//! in `export_module!` (keyword arguments, ABI v2) exactly like `maglev.core`.

/// Module name as imported by Levitas code: `import maglev.ui as ui`.
pub const MODULE_NAME: &str = "maglev.ui";

/// Layout helpers and primitives (SPEC §6.1 - §6.7).
pub const PRIMITIVES: &[&str] = &[
    "box",
    "spacer",
    "row",
    "col",
    "stack",
    "text",
    "image",
    "icon",
    "scroll_area",
    "text_input",
    "overlay",
    "drag_region",
    "window_buttons",
];

/// Styling, themes, fonts and motion object factories (SPEC §8, §9).
pub const FUNCTIONS: &[&str] = &[
    "style",
    "transition",
    "cubic_bezier",
    "keyframes",
    "define_theme",
    "set_theme",
    "active_theme",
    "load_font",
];

/// Module constants: the built-in themes (SPEC §8.7).
pub const CONSTANTS: &[&str] = &["light", "dark"];

/// Host value types exposed by `maglev.ui`.
pub const HOST_TYPES: &[&str] = &[
    "widget",
    "event",
    "style_table",
    "theme",
    "token",
    "keyframes",
    "cubic_bezier",
];

/// Default event object fields shared by every event (SPEC §7.2).
pub const EVENT_FIELDS: &[&str] = &[
    "kind",
    "target",
    "current_target",
    "modifiers",
    "ctrl",
    "shift",
    "alt",
    "meta",
];

/// Event object methods (SPEC §7.2).
pub const EVENT_METHODS: &[&str] = &["stop_propagation", "prevent_default"];

/// Every function name exported by `maglev.ui` (primitives + factories).
pub fn all_functions() -> impl Iterator<Item = &'static str> {
    PRIMITIVES.iter().copied().chain(FUNCTIONS.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::{CONSTANTS, HOST_TYPES, MODULE_NAME, PRIMITIVES, all_functions};

    #[test]
    fn manifest_covers_primitives_and_constants() {
        assert_eq!(MODULE_NAME, "maglev.ui");
        assert_eq!(PRIMITIVES.len(), 13);
        assert!(all_functions().any(|name| name == "text_input"));
        assert!(CONSTANTS.contains(&"light") && CONSTANTS.contains(&"dark"));
        assert!(HOST_TYPES.contains(&"widget"));
    }
}
