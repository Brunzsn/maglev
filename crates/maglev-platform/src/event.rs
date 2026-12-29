use crate::ime::ImeEvent;
use crate::system::SystemAppearance;

/// Mouse buttons reported in pointer events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

/// Keyboard modifier state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

impl Modifiers {
    pub const NONE: Self = Self {
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
    };

    pub fn any(&self) -> bool {
        self.ctrl || self.shift || self.alt || self.meta
    }
}

/// Normalized key event (logical key + physical code + optional text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: String,
    pub code: String,
    pub text: Option<String>,
    pub modifiers: Modifiers,
    pub repeat: bool,
}

/// Platform events normalized from winit/Win32 and consumed by the engine.
#[derive(Debug, Clone, PartialEq)]
pub enum PlatformEvent {
    CloseRequested,
    Closed,
    Focused,
    Blurred,
    Resized {
        width: u32,
        height: u32,
    },
    ScaleFactorChanged {
        scale_factor: f64,
    },
    PointerMoved {
        x: f64,
        y: f64,
    },
    PointerDown {
        button: MouseButton,
        x: f64,
        y: f64,
        modifiers: Modifiers,
    },
    PointerUp {
        button: MouseButton,
        x: f64,
        y: f64,
        modifiers: Modifiers,
    },
    PointerLeft,
    Wheel {
        delta_x: f64,
        delta_y: f64,
        modifiers: Modifiers,
    },
    KeyDown(KeyEvent),
    KeyUp(KeyEvent),
    TextInput {
        text: String,
    },
    Ime(ImeEvent),
    FileDropped {
        paths: Vec<String>,
    },
    SystemThemeChanged {
        appearance: SystemAppearance,
    },
    Hotkey {
        accelerator: String,
    },
    RedrawRequested,
}

#[cfg(test)]
mod tests {
    use super::Modifiers;

    #[test]
    fn modifiers_default_to_none() {
        let none = Modifiers::default();
        assert_eq!(none, Modifiers::NONE);
        assert!(!none.any());
        assert!(
            Modifiers {
                ctrl: true,
                ..Modifiers::NONE
            }
            .any()
        );
    }
}
