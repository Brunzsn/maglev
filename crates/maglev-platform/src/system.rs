use maglev_style::Color;

/// System appearance detected from Windows (dark mode + accent color), feeding
/// reactive theme state (SPEC §1, ARCHITECTURE §10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SystemAppearance {
    pub dark: bool,
    pub accent: Option<Color>,
}
