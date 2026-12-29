use std::fmt;

/// Parsed global accelerator such as `"Ctrl+Shift+Space"` (SPEC §5.5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Accelerator {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub super_key: bool,
    pub key: String,
}

/// Why an accelerator string was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcceleratorError {
    Empty,
    MissingKey,
    UnknownToken(String),
}

impl fmt::Display for AcceleratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "accelerator is empty"),
            Self::MissingKey => write!(f, "accelerator has no key"),
            Self::UnknownToken(token) => write!(f, "invalid accelerator token '{token}'"),
        }
    }
}

impl std::error::Error for AcceleratorError {}

impl Accelerator {
    /// Parses `"Ctrl+Shift+Space"` (modifiers: Ctrl/Control, Shift, Alt,
    /// Super/Win/Meta; the last non-modifier token is the key).
    pub fn parse(text: &str) -> Result<Self, AcceleratorError> {
        if text.trim().is_empty() {
            return Err(AcceleratorError::Empty);
        }
        let mut accelerator = Self {
            ctrl: false,
            shift: false,
            alt: false,
            super_key: false,
            key: String::new(),
        };
        for raw in text.split('+') {
            let token = raw.trim();
            if token.is_empty() {
                return Err(AcceleratorError::MissingKey);
            }
            match token.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => accelerator.ctrl = true,
                "shift" => accelerator.shift = true,
                "alt" => accelerator.alt = true,
                "super" | "win" | "meta" => accelerator.super_key = true,
                _ => {
                    if accelerator.key.is_empty() {
                        accelerator.key = canonical_key(token);
                    } else {
                        return Err(AcceleratorError::UnknownToken(token.to_owned()));
                    }
                }
            }
        }
        if accelerator.key.is_empty() {
            return Err(AcceleratorError::MissingKey);
        }
        Ok(accelerator)
    }

    /// Canonical Win32-style notation (`"Ctrl+Shift+Space"`).
    pub fn to_notation(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.super_key {
            parts.push("Super".to_owned());
        }
        parts.push(self.key.clone());
        parts.join("+")
    }
}

impl fmt::Display for Accelerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_notation())
    }
}

fn canonical_key(token: &str) -> String {
    match token.to_ascii_lowercase().as_str() {
        "space" => "Space".to_owned(),
        "enter" | "return" => "Enter".to_owned(),
        "esc" | "escape" => "Escape".to_owned(),
        "tab" => "Tab".to_owned(),
        "backspace" => "Backspace".to_owned(),
        "delete" | "del" => "Delete".to_owned(),
        "other" => token.to_ascii_uppercase(),
        _ if token.chars().count() == 1 => token.to_ascii_uppercase(),
        _ => {
            let mut chars = token.chars();
            match chars.next() {
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_ascii_lowercase()
                }
                None => String::new(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Accelerator, AcceleratorError};

    #[test]
    fn parses_and_round_trips() {
        let acc = Accelerator::parse("ctrl + shift + space").expect("valid accelerator");
        assert!(acc.ctrl && acc.shift && !acc.alt && !acc.super_key);
        assert_eq!(acc.key, "Space");
        assert_eq!(acc.to_notation(), "Ctrl+Shift+Space");

        let acc = Accelerator::parse("Win+K").expect("valid accelerator");
        assert!(acc.super_key);
        assert_eq!(acc.key, "K");
        assert_eq!(acc.to_string(), "Super+K");
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(Accelerator::parse(""), Err(AcceleratorError::Empty));
        assert_eq!(
            Accelerator::parse("Ctrl+Shift"),
            Err(AcceleratorError::MissingKey)
        );
        assert_eq!(
            Accelerator::parse("Ctrl+"),
            Err(AcceleratorError::MissingKey)
        );
        assert_eq!(
            Accelerator::parse("Ctrl+A+B"),
            Err(AcceleratorError::UnknownToken("B".to_owned()))
        );
    }
}
