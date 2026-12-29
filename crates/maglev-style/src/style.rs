use std::collections::BTreeMap;

use crate::value::StyleValue;

/// State keys that may appear as nested blocks in a style map (SPEC §8.3).
pub const STATE_KEYS: [&str; 9] = [
    ":hover",
    ":active",
    ":focus",
    ":focus_visible",
    ":disabled",
    ":checked",
    ":selected",
    ":dragging",
    ":open",
];

/// Presence blocks (SPEC §9.3).
pub const BLOCK_KEYS: [&str; 2] = ["enter", "exit"];

/// Returns `true` for the state keys of SPEC §8.3.
pub fn is_state_key(key: &str) -> bool {
    STATE_KEYS.contains(&key)
}

/// An ordered style map: snake_case CSS properties, state keys, `enter` /
/// `exit` blocks and `animation` (SPEC §8.1).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StyleMap {
    entries: BTreeMap<String, StyleValue>,
}

impl StyleMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<StyleValue>) {
        self.entries.insert(key.into(), value.into());
    }

    /// Builder-style insert: `StyleMap::new().with("padding", 12)`.
    pub fn with(mut self, key: impl Into<String>, value: impl Into<StyleValue>) -> Self {
        self.insert(key, value);
        self
    }

    pub fn get(&self, key: &str) -> Option<&StyleValue> {
        self.entries.get(key)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &StyleValue)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Merges two style maps left to right: `overlay` wins on conflicts, while
/// nested blocks (state keys, `enter`, `exit`) merge recursively
/// (SPEC §8.2).
pub fn merge(base: &StyleMap, overlay: &StyleMap) -> StyleMap {
    let mut out = base.clone();
    for (key, value) in overlay.iter() {
        match (out.entries.get(key), value) {
            (Some(StyleValue::Block(base_block)), StyleValue::Block(overlay_block)) => {
                let merged = merge(base_block, overlay_block);
                out.entries
                    .insert(key.to_owned(), StyleValue::Block(merged));
            }
            _ => {
                out.entries.insert(key.to_owned(), value.clone());
            }
        }
    }
    out
}

/// Named collection of style maps returned by `ui.style({...})` (SPEC §8.2).
/// In Levitas, `styles.root` is a host property read on this table.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StyleSheet {
    entries: BTreeMap<String, StyleMap>,
}

impl StyleSheet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, name: impl Into<String>, map: StyleMap) {
        self.entries.insert(name.into(), map);
    }

    pub fn get(&self, name: &str) -> Option<&StyleMap> {
        self.entries.get(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{StyleMap, StyleSheet, StyleValue, is_state_key, merge};

    #[test]
    fn merge_overrides_and_deep_merges_state_blocks() {
        let base = StyleMap::new().with("padding", 16).with(
            ":hover",
            StyleMap::new()
                .with("background_color", "#111111")
                .with("opacity", 0.9),
        );
        let overlay = StyleMap::new()
            .with("padding", 8)
            .with(":hover", StyleMap::new().with("opacity", 1.0));
        let merged = merge(&base, &overlay);
        assert_eq!(merged.get("padding"), Some(&StyleValue::Number(8.0)));
        let Some(StyleValue::Block(hover)) = merged.get(":hover") else {
            panic!("hover block missing");
        };
        assert_eq!(
            hover.get("background_color"),
            Some(&StyleValue::String("#111111".to_owned()))
        );
        assert_eq!(hover.get("opacity"), Some(&StyleValue::Number(1.0)));
    }

    #[test]
    fn state_keys_are_known() {
        assert!(is_state_key(":focus_visible"));
        assert!(!is_state_key(":nope"));
        assert!(!is_state_key("enter"));
    }

    #[test]
    fn sheet_lookup_by_name() {
        let mut sheet = StyleSheet::new();
        sheet.insert("root", StyleMap::new().with("gap", 8));
        assert_eq!(sheet.names().collect::<Vec<_>>(), vec!["root"]);
        assert!(sheet.get("root").is_some());
        assert!(sheet.get("missing").is_none());
    }
}
