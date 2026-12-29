use maglev_style::Color;

/// DWM system backdrop on Windows 11 (SPEC §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backdrop {
    #[default]
    None,
    Mica,
    Acrylic,
    Tabbed,
}

impl Backdrop {
    /// Parses the Levitas option string (`"none"`, `"mica"`, `"acrylic"`, `"tabbed"`).
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "none" => Some(Self::None),
            "mica" => Some(Self::Mica),
            "acrylic" => Some(Self::Acrylic),
            "tabbed" => Some(Self::Tabbed),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Mica => "mica",
            Self::Acrylic => "acrylic",
            Self::Tabbed => "tabbed",
        }
    }
}

/// Window creation options (SPEC §5.1 options map, without callbacks).
#[derive(Debug, Clone, PartialEq)]
pub struct WindowOptions {
    pub title: String,
    /// Initial inner size in logical pixels.
    pub size: (u32, u32),
    pub min_size: Option<(u32, u32)>,
    pub max_size: Option<(u32, u32)>,
    pub resizable: bool,
    /// `false` selects custom chrome drawn with `drag_region` / `window_buttons`.
    pub decorations: bool,
    pub transparent: bool,
    pub backdrop: Backdrop,
    pub background_color: Option<Color>,
    pub centered: bool,
    /// Project-relative icon path.
    pub icon_path: Option<String>,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            title: "Maglev".to_owned(),
            size: (1024, 720),
            min_size: None,
            max_size: None,
            resizable: true,
            decorations: true,
            transparent: false,
            backdrop: Backdrop::None,
            background_color: None,
            centered: true,
            icon_path: None,
        }
    }
}

/// Imperative commands the engine sends to the live platform window (the
/// runtime behind `win.set_*` / `win.close()` etc., SPEC §5.1).
#[derive(Debug, Clone, PartialEq)]
pub enum WindowCommand {
    SetTitle(String),
    SetSize(u32, u32),
    SetMinSize(Option<(u32, u32)>),
    SetMaxSize(Option<(u32, u32)>),
    SetResizable(bool),
    SetDecorations(bool),
    SetBackdrop(Backdrop),
    SetBackgroundColor(Option<Color>),
    Minimize,
    Maximize,
    ToggleMaximize,
    SetFullscreen(bool),
    Focus,
    Close,
}

#[cfg(test)]
mod tests {
    use super::{Backdrop, WindowOptions};

    #[test]
    fn defaults_and_backdrop_names() {
        let options = WindowOptions::default();
        assert_eq!(options.title, "Maglev");
        assert_eq!(options.size, (1024, 720));
        assert!(options.decorations);
        assert_eq!(Backdrop::parse("mica"), Some(Backdrop::Mica));
        assert_eq!(Backdrop::parse("glass"), None);
        assert_eq!(Backdrop::Acrylic.name(), "acrylic");
    }
}
