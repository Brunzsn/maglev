use crate::value::StyleValue;

/// Easing curve for transitions and keyframes (SPEC §8.5).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Easing {
    Linear,
    #[default]
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
    CubicBezier {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
}

impl Easing {
    /// Parses the snake_case easing names accepted in specs and keyframe
    /// shorthands. `ui.cubic_bezier(x1, y1, x2, y2)` maps to `CubicBezier`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "linear" => Some(Self::Linear),
            "ease" => Some(Self::Ease),
            "ease_in" => Some(Self::EaseIn),
            "ease_out" => Some(Self::EaseOut),
            "ease_in_out" => Some(Self::EaseInOut),
            _ => None,
        }
    }
}

/// Transition declaration attached to a style value with
/// `ui.transition(value, spec)` (SPEC §8.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransitionSpec {
    pub duration_ms: u32,
    pub delay_ms: u32,
    pub easing: Easing,
}

impl TransitionSpec {
    pub fn new(duration_ms: u32) -> Self {
        Self {
            duration_ms,
            delay_ms: 0,
            easing: Easing::default(),
        }
    }

    pub fn with_delay(mut self, delay_ms: u32) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    pub fn with_easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }
}

impl Default for TransitionSpec {
    fn default() -> Self {
        Self::new(150)
    }
}

/// Wraps `value` with a transition (the runtime behind `ui.transition`).
pub fn transition(value: impl Into<StyleValue>, spec: TransitionSpec) -> StyleValue {
    StyleValue::Transition {
        value: Box::new(value.into()),
        spec,
    }
}

#[cfg(test)]
mod tests {
    use super::{Easing, TransitionSpec, transition};

    #[test]
    fn parses_names_and_wraps_values() {
        assert_eq!(Easing::parse("ease_out"), Some(Easing::EaseOut));
        assert_eq!(Easing::parse("bounce"), None);
        let wrapped = transition(
            1.0_f64,
            TransitionSpec::new(180).with_easing(Easing::EaseOut),
        );
        match wrapped {
            super::StyleValue::Transition { value, spec } => {
                assert_eq!(value.as_number(), Some(1.0));
                assert_eq!(spec.duration_ms, 180);
                assert_eq!(spec.easing, Easing::EaseOut);
            }
            other => panic!("expected transition, got {other:?}"),
        }
    }
}
