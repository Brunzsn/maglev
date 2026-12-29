use maglev_style::StyleMap;

/// CSS `display` values supported by the layout engine (SPEC §8.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Display {
    #[default]
    Flex,
    Grid,
    Block,
    None,
}

/// CSS `flex-direction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

/// Four-sided edge lengths in logical pixels (padding / margin).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Edges {
    pub const fn all(value: f64) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub const fn xy(horizontal: f64, vertical: f64) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    pub fn horizontal(&self) -> f64 {
        self.left + self.right
    }

    pub fn vertical(&self) -> f64 {
        self.top + self.bottom
    }
}

/// A CSS length used by layout properties.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Dimension {
    #[default]
    Auto,
    Px(f64),
    Percent(f64),
}

/// Layout-relevant projection of a resolved style map.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutStyle {
    pub display: Display,
    pub flex_direction: FlexDirection,
    pub gap: f64,
    pub padding: Edges,
    pub margin: Edges,
    pub width: Dimension,
    pub height: Dimension,
    pub min_width: Dimension,
    pub min_height: Dimension,
    pub max_width: Dimension,
    pub max_height: Dimension,
    pub flex_grow: f64,
    pub flex_shrink: f64,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            gap: 0.0,
            padding: Edges::default(),
            margin: Edges::default(),
            width: Dimension::Auto,
            height: Dimension::Auto,
            min_width: Dimension::Auto,
            min_height: Dimension::Auto,
            max_width: Dimension::Auto,
            max_height: Dimension::Auto,
            flex_grow: 0.0,
            flex_shrink: 1.0,
        }
    }
}

/// Extracts the layout-relevant subset of a resolved style map.
///
/// TODO(impl): read `display`, flex/grid keys, spacing and size keys from
/// `map`; scaffolding returns the defaults.
pub fn from_style_map(map: &StyleMap) -> LayoutStyle {
    let _ = map;
    LayoutStyle::default()
}

#[cfg(test)]
mod tests {
    use super::{Dimension, Display, Edges, FlexDirection, LayoutStyle};
    use maglev_style::StyleMap;

    #[test]
    fn defaults_match_css_initial_values() {
        let style = LayoutStyle::default();
        assert_eq!(style.display, Display::Flex);
        assert_eq!(style.flex_direction, FlexDirection::Row);
        assert_eq!(style.flex_shrink, 1.0);
        assert_eq!(style.width, Dimension::Auto);
        assert_eq!(Edges::xy(4.0, 8.0).horizontal(), 8.0);
        assert_eq!(super::from_style_map(&StyleMap::new()), style);
    }
}
