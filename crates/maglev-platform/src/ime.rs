/// IME events for text inputs (SPEC §7.2 / ARCHITECTURE §10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImeEvent {
    Enabled,
    Disabled,
    /// Composition update: preedit text and optional cursor byte range.
    Preedit {
        text: String,
        cursor: Option<(usize, usize)>,
    },
    /// Committed text inserted into the field.
    Commit(String),
}
