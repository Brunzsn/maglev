use std::collections::BTreeMap;
use std::fmt;

use maglev_style::StyleMap;

/// One stop of a keyframe track (`from` = 0.0, `to` = 1.0, `"50%"` = 0.5).
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeStop {
    pub offset: f32,
    pub style: StyleMap,
}

/// A named keyframe track registered with `ui.keyframes(name, frames)`
/// (SPEC §9.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Keyframes {
    pub name: String,
    pub stops: Vec<KeyframeStop>,
}

/// Validation errors for keyframe registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotionError {
    EmptyKeyframes(String),
    InvalidOffset(String),
}

impl fmt::Display for MotionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKeyframes(name) => write!(f, "keyframes '{name}' have no frames"),
            Self::InvalidOffset(message) => write!(f, "invalid keyframe offset: {message}"),
        }
    }
}

impl std::error::Error for MotionError {}

/// Global named keyframe registry. Re-registering a name replaces it.
#[derive(Debug, Clone, Default)]
pub struct KeyframesRegistry {
    tracks: BTreeMap<String, Keyframes>,
}

impl KeyframesRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a track. `frames` is a list of (offset in 0.0..=1.0, style).
    pub fn register(
        &mut self,
        name: impl Into<String>,
        frames: Vec<(f32, StyleMap)>,
    ) -> Result<(), MotionError> {
        let name = name.into();
        if frames.is_empty() {
            return Err(MotionError::EmptyKeyframes(name));
        }
        let mut stops = Vec::with_capacity(frames.len());
        for (offset, style) in frames {
            if !offset.is_finite() || !(0.0..=1.0).contains(&offset) {
                return Err(MotionError::InvalidOffset(format!(
                    "offset {offset} is outside 0%..=100%"
                )));
            }
            stops.push(KeyframeStop { offset, style });
        }
        stops.sort_by(|a, b| a.offset.total_cmp(&b.offset));
        self.tracks.insert(name.clone(), Keyframes { name, stops });
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&Keyframes> {
        self.tracks.get(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.tracks.keys().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyframesRegistry, MotionError};
    use maglev_style::StyleMap;

    #[test]
    fn register_replaces_and_validates() {
        let mut registry = KeyframesRegistry::new();
        assert_eq!(
            registry.register("spin", Vec::new()),
            Err(MotionError::EmptyKeyframes("spin".to_owned()))
        );
        assert!(matches!(
            registry.register("spin", vec![(1.5, StyleMap::new())]),
            Err(MotionError::InvalidOffset(_))
        ));
        registry
            .register(
                "spin",
                vec![
                    (1.0, StyleMap::new().with("transform", "rotate(360deg)")),
                    (0.0, StyleMap::new().with("transform", "rotate(0deg)")),
                ],
            )
            .expect("valid keyframes");
        let track = registry.get("spin").expect("registered");
        assert_eq!(track.stops[0].offset, 0.0);
        assert_eq!(track.stops[1].offset, 1.0);
        assert_eq!(registry.len(), 1);
    }
}
