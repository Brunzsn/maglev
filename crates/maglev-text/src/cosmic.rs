use crate::backend::{Glyph, ShapedLine, ShapedText, TextLayout};
use crate::style::TextStyle;

/// Default shaping backend: cosmic-text for shaping/line breaking, swash for
/// glyph rasterization.
///
/// Scaffolding: one line, heuristic advance per character, no shaping.
/// TODO(impl): real cosmic-text layout, wrapping at `max_width`, bidi, clusters.
#[derive(Debug, Clone, Copy, Default)]
pub struct CosmicTextBackend;

impl CosmicTextBackend {
    pub fn new() -> Self {
        Self
    }
}

impl TextLayout for CosmicTextBackend {
    fn layout(&self, text: &str, style: &TextStyle, max_width: Option<f32>) -> ShapedText {
        let _ = max_width;
        let advance = style.font_size * 0.5;
        let mut glyphs = Vec::new();
        let mut cursor = 0.0_f32;
        for (index, ch) in text.chars().enumerate() {
            glyphs.push(Glyph {
                glyph_id: ch as u32,
                x: cursor,
                y: 0.0,
                advance,
                cluster: index as u32,
            });
            cursor += advance + style.letter_spacing;
        }
        let height = style.font_size * style.line_height;
        ShapedText {
            lines: vec![ShapedLine {
                glyphs,
                width: cursor,
                height,
                baseline: style.font_size,
            }],
            width: cursor,
            height,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CosmicTextBackend;
    use crate::backend::TextLayout;
    use crate::style::TextStyle;

    #[test]
    fn heuristic_layout_produces_glyphs_per_char() {
        let shaped = CosmicTextBackend::new().layout("abc", &TextStyle::default(), None);
        assert_eq!(shaped.lines.len(), 1);
        assert_eq!(shaped.lines[0].glyphs.len(), 3);
        assert!(shaped.width > 0.0);
        assert!(shaped.height > 0.0);
    }
}
