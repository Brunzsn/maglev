use std::fmt;

/// Clipboard payloads (SPEC: OS integration list - clipboard text and images).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardContent {
    Text(String),
    Image {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    },
}

/// Platform-layer errors that surface as catchable `"host"` errors in Levitas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    Unavailable(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(what) => write!(f, "{what} is unavailable"),
        }
    }
}

impl std::error::Error for PlatformError {}

/// OS clipboard abstraction (Win32 `CF_UNICODETEXT` / `CF_DIBV5` in the real backend).
pub trait Clipboard {
    fn read(&mut self) -> Result<Option<ClipboardContent>, PlatformError>;
    fn write(&mut self, content: ClipboardContent) -> Result<(), PlatformError>;
}

/// In-memory clipboard used by tests and headless runs.
#[derive(Debug, Default)]
pub struct MemoryClipboard {
    content: Option<ClipboardContent>,
}

impl MemoryClipboard {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Clipboard for MemoryClipboard {
    fn read(&mut self) -> Result<Option<ClipboardContent>, PlatformError> {
        Ok(self.content.clone())
    }

    fn write(&mut self, content: ClipboardContent) -> Result<(), PlatformError> {
        self.content = Some(content);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Clipboard, ClipboardContent, MemoryClipboard};

    #[test]
    fn memory_clipboard_round_trips_text() {
        let mut clipboard = MemoryClipboard::new();
        assert_eq!(clipboard.read(), Ok(None));
        clipboard
            .write(ClipboardContent::Text("hello".to_owned()))
            .expect("write");
        assert_eq!(
            clipboard.read(),
            Ok(Some(ClipboardContent::Text("hello".to_owned())))
        );
    }
}
