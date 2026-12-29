/// Font style for text runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontStyle {
    #[default]
    Normal,
    Italic,
}

/// Resolved typography for a text run.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
    pub font_style: FontStyle,
    pub line_height: f32,
    pub letter_spacing: f32,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_family: "Segoe UI Variable Text".to_owned(),
            font_size: 14.0,
            font_weight: 400,
            font_style: FontStyle::Normal,
            line_height: 1.5,
            letter_spacing: 0.0,
        }
    }
}
