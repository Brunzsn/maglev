use crate::color::Color;
use crate::style::StyleMap;
use crate::theme::TokenHandle;
use crate::transition::TransitionSpec;

/// A single value inside a Maglev style map (SPEC §8.1).
#[derive(Debug, Clone, PartialEq)]
pub enum StyleValue {
    /// Logical pixels, or a unitless factor depending on the property.
    Number(f64),
    /// Keywords, units (`"auto"`, `"50%"`), gradients, transforms, colors as text.
    String(String),
    /// A parsed color.
    Color(Color),
    /// A live theme role handle such as `ui.light.accent` (SPEC §8.7).
    Token(TokenHandle),
    /// A value wrapped by `ui.transition(value, spec)` (SPEC §8.5).
    Transition {
        value: Box<StyleValue>,
        spec: TransitionSpec,
    },
    /// A nested block: state keys (`:hover`, ...), `enter` / `exit`.
    Block(StyleMap),
}

impl StyleValue {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_block(&self) -> bool {
        matches!(self, Self::Block(_))
    }

    /// The underlying value a transition wrapper animates toward.
    pub fn transition_target(&self) -> &StyleValue {
        match self {
            Self::Transition { value, .. } => value.transition_target(),
            other => other,
        }
    }
}

impl From<f64> for StyleValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<f32> for StyleValue {
    fn from(value: f32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<i32> for StyleValue {
    fn from(value: i32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<&str> for StyleValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for StyleValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<Color> for StyleValue {
    fn from(value: Color) -> Self {
        Self::Color(value)
    }
}

impl From<TokenHandle> for StyleValue {
    fn from(value: TokenHandle) -> Self {
        Self::Token(value)
    }
}

impl From<StyleMap> for StyleValue {
    fn from(value: StyleMap) -> Self {
        Self::Block(value)
    }
}
