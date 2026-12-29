use crate::style::TextStyle;

/// One positioned glyph produced by a shaping backend.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Glyph {
    pub glyph_id: u32,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    pub cluster: u32,
}

/// One laid-out line of glyphs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapedLine {
    pub glyphs: Vec<Glyph>,
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
}

/// Result of shaping/breaking a text run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapedText {
    pub lines: Vec<ShapedLine>,
    pub width: f32,
    pub height: f32,
}

/// Pluggable text shaping + line breaking boundary.
pub trait TextLayout {
    fn layout(&self, text: &str, style: &TextStyle, max_width: Option<f32>) -> ShapedText;
}
