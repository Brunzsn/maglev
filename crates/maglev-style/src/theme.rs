use std::collections::BTreeMap;

use crate::color::Color;

/// Color role names exposed by every theme (13 roles, SPEC §8.7).
pub const COLOR_ROLES: [&str; 13] = [
    "bg",
    "surface",
    "surface_raised",
    "text",
    "text_muted",
    "accent",
    "accent_text",
    "border",
    "border_strong",
    "danger",
    "warning",
    "success",
    "focus_ring",
];

/// One role value stored in a theme.
#[derive(Debug, Clone, PartialEq)]
pub enum ThemeValue {
    Color(Color),
    Number(f64),
    Text(String),
}

/// A live reference to a theme role, resolved through the **active** theme at
/// paint time (SPEC §8.7). Property access on a Theme handle in Levitas
/// (`ui.light.accent`) produces one of these.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TokenHandle {
    role: String,
}

impl TokenHandle {
    pub fn new(role: impl Into<String>) -> Self {
        Self { role: role.into() }
    }

    pub fn role(&self) -> &str {
        &self.role
    }
}

/// A theme: role name -> value (colors, radii, spacing, typography).
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    name: String,
    values: BTreeMap<String, ThemeValue>,
}

impl Theme {
    pub fn new(
        name: impl Into<String>,
        values: impl IntoIterator<Item = (String, ThemeValue)>,
    ) -> Self {
        Self {
            name: name.into(),
            values: values.into_iter().collect(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn get(&self, role: &str) -> Option<&ThemeValue> {
        self.values.get(role)
    }

    /// Live role handle for `role` (property access on a Theme handle).
    pub fn token(&self, role: &str) -> TokenHandle {
        TokenHandle::new(role)
    }

    /// Plain snapshot value (the `.value("role")` accessor, SPEC §8.7).
    pub fn value(&self, role: &str) -> Option<ThemeValue> {
        self.values.get(role).cloned()
    }

    pub fn roles(&self) -> impl Iterator<Item = &str> {
        self.values.keys().map(String::as_str)
    }

    /// Returns a copy of this theme with `overrides` applied
    /// (the runtime behind `ui.define_theme`).
    pub fn with_overrides(
        &self,
        overrides: impl IntoIterator<Item = (String, ThemeValue)>,
    ) -> Self {
        let mut next = self.clone();
        for (role, value) in overrides {
            next.values.insert(role, value);
        }
        next
    }

    /// Built-in light theme (neutral minimal palette, SPEC §8.7).
    pub fn light() -> Self {
        Self::from_palette(
            "light",
            [
                0xF7F7F8, // bg
                0xFFFFFF, // surface
                0xFFFFFF, // surface_raised
                0x111113, // text
                0x6B7280, // text_muted
                0x6E56CF, // accent
                0xFFFFFF, // accent_text
                0xE4E4E7, // border
                0xD4D4D8, // border_strong
                0xE5484D, // danger
                0xF5A524, // warning
                0x30A46C, // success
                0x6E56CF, // focus_ring
            ],
        )
    }

    /// Built-in dark theme (neutral minimal palette, SPEC §8.7).
    pub fn dark() -> Self {
        Self::from_palette(
            "dark",
            [
                0x0B0B0F, // bg
                0x141418, // surface
                0x1C1C22, // surface_raised
                0xEDEDF0, // text
                0x8B8B94, // text_muted
                0x6E56CF, // accent
                0xFFFFFF, // accent_text
                0x26262C, // border
                0x35353D, // border_strong
                0xFF6369, // danger
                0xFFB224, // warning
                0x46A758, // success
                0x8B7CF6, // focus_ring
            ],
        )
    }

    fn from_palette(name: &str, colors: [u32; 13]) -> Self {
        let mut values: BTreeMap<String, ThemeValue> = BTreeMap::new();
        for (role, hex) in COLOR_ROLES.iter().zip(colors) {
            values.insert(
                (*role).to_owned(),
                ThemeValue::Color(Color::rgb(
                    ((hex >> 16) & 0xFF) as u8,
                    ((hex >> 8) & 0xFF) as u8,
                    (hex & 0xFF) as u8,
                )),
            );
        }
        // Radii scale (px).
        for (role, px) in [
            ("radius_sm", 4.0),
            ("radius_md", 8.0),
            ("radius_lg", 12.0),
            ("radius_full", 9999.0),
        ] {
            values.insert(role.to_owned(), ThemeValue::Number(px));
        }
        // Spacing scale (px).
        for (role, px) in [
            ("space_1", 4.0),
            ("space_2", 8.0),
            ("space_3", 12.0),
            ("space_4", 16.0),
            ("space_6", 24.0),
            ("space_8", 32.0),
        ] {
            values.insert(role.to_owned(), ThemeValue::Number(px));
        }
        // Typography tokens.
        values.insert(
            "font_family".to_owned(),
            ThemeValue::Text("Segoe UI Variable Text".to_owned()),
        );
        for (role, size) in [
            ("font_size_sm", 12.0),
            ("font_size_md", 14.0),
            ("font_size_lg", 16.0),
            ("font_size_xl", 20.0),
            ("font_size_2xl", 24.0),
            ("font_weight_normal", 400.0),
            ("font_weight_medium", 500.0),
            ("font_weight_semibold", 600.0),
            ("font_weight_bold", 700.0),
            ("line_height_tight", 1.25),
            ("line_height_normal", 1.5),
        ] {
            values.insert(role.to_owned(), ThemeValue::Number(size));
        }
        Self::new(name, values)
    }
}

/// `ui.define_theme(overrides, base: theme)`: every role not overridden is
/// copied from `base` (SPEC §8.7).
pub fn define_theme(
    overrides: impl IntoIterator<Item = (String, ThemeValue)>,
    base: &Theme,
) -> Theme {
    base.with_overrides(overrides)
}

#[cfg(test)]
mod tests {
    use super::{COLOR_ROLES, Theme, ThemeValue, define_theme};
    use crate::color::Color;

    #[test]
    fn built_in_themes_define_every_color_role() {
        for theme in [Theme::light(), Theme::dark()] {
            for role in COLOR_ROLES {
                assert!(matches!(theme.value(role), Some(ThemeValue::Color(_))));
            }
            assert!(theme.value("radius_md").is_some());
            assert!(theme.value("font_family").is_some());
        }
    }

    #[test]
    fn token_is_a_live_role_handle_and_value_is_a_snapshot() {
        let light = Theme::light();
        let token = light.token("accent");
        assert_eq!(token.role(), "accent");
        assert_eq!(
            light.value("accent"),
            Some(ThemeValue::Color(Color::rgb(0x6E, 0x56, 0xCF)))
        );
    }

    #[test]
    fn define_theme_overrides_on_top_of_base() {
        let custom = define_theme(
            [("accent".to_owned(), ThemeValue::Color(Color::rgb(1, 2, 3)))],
            &Theme::dark(),
        );
        assert_eq!(custom.name(), "dark");
        assert_eq!(
            custom.value("accent"),
            Some(ThemeValue::Color(Color::rgb(1, 2, 3)))
        );
        assert_eq!(
            Theme::dark().value("accent"),
            Some(ThemeValue::Color(Color::rgb(0x6E, 0x56, 0xCF)))
        );
    }
}
