use std::fmt;

/// Font registry: the system UI family plus fonts added through
/// `ui.load_font(path)` (SPEC §8.8).
#[derive(Debug, Clone)]
pub struct FontRegistry {
    families: Vec<String>,
}

impl Default for FontRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl FontRegistry {
    /// Windows 11 system UI family (SPEC §8.8).
    pub const SYSTEM_DEFAULT: &'static str = "Segoe UI Variable Text";

    pub fn new() -> Self {
        Self {
            families: vec![Self::SYSTEM_DEFAULT.to_owned()],
        }
    }

    /// Registers raw font bytes and returns the family name.
    ///
    /// TODO(impl): parse the font with the shaping backend and return its real
    /// family name. Scaffolding only rejects empty data and records a placeholder.
    pub fn load_font(&mut self, data: &[u8]) -> Result<String, FontError> {
        if data.is_empty() {
            return Err(FontError::EmptyData);
        }
        let family = format!("Loaded Font {}", self.families.len());
        self.families.push(family.clone());
        Ok(family)
    }

    pub fn families(&self) -> &[String] {
        &self.families
    }

    pub fn has_family(&self, family: &str) -> bool {
        self.families.iter().any(|known| known == family)
    }
}

/// Errors returned by `ui.load_font` (catchable `"io"` / `"value"` errors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    EmptyData,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyData => write!(f, "font data is empty"),
        }
    }
}

impl std::error::Error for FontError {}

#[cfg(test)]
mod tests {
    use super::{FontError, FontRegistry};

    #[test]
    fn starts_with_system_family_and_loads_more() {
        let mut registry = FontRegistry::new();
        assert!(registry.has_family(FontRegistry::SYSTEM_DEFAULT));
        assert_eq!(registry.load_font(&[]), Err(FontError::EmptyData));
        let family = registry.load_font(&[1, 2, 3]);
        assert!(family.is_ok());
        if let Ok(name) = family {
            assert!(registry.has_family(&name));
        }
    }
}
