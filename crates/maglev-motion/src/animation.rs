use maglev_style::Easing;

/// Iteration count of an animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Iterations {
    Count(u32),
    Infinite,
}

/// Parsed `animation` shorthand (SPEC §9.2):
/// `<name> <duration>[ms|s] <easing> <iterations> [delay]`.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationSpec {
    pub name: String,
    pub duration_ms: u32,
    pub easing: Easing,
    pub iterations: Iterations,
    pub delay_ms: u32,
}

/// Defaults per SPEC §9.2: duration 300ms, easing `ease`, iterations 1.
pub const DEFAULT_DURATION_MS: u32 = 300;

/// Parses the `animation` shorthand. Returns `None` for invalid tokens.
pub fn parse_animation(shorthand: &str) -> Option<AnimationSpec> {
    let mut tokens = shorthand.split_whitespace();
    let name = tokens.next()?.to_owned();
    let mut duration_ms: Option<u32> = None;
    let mut delay_ms: u32 = 0;
    let mut easing = Easing::Ease;
    let mut iterations = Iterations::Count(1);

    for token in tokens {
        if let Some(ms) = parse_time(token) {
            if duration_ms.is_none() {
                duration_ms = Some(ms);
            } else {
                delay_ms = ms;
            }
        } else if token == "infinite" {
            iterations = Iterations::Infinite;
        } else if let Ok(count) = token.parse::<u32>() {
            iterations = Iterations::Count(count);
        } else {
            easing = Easing::parse(token)?;
        }
    }

    Some(AnimationSpec {
        name,
        duration_ms: duration_ms.unwrap_or(DEFAULT_DURATION_MS),
        easing,
        iterations,
        delay_ms,
    })
}

fn parse_time(token: &str) -> Option<u32> {
    if let Some(ms) = token.strip_suffix("ms") {
        return ms.parse::<u32>().ok();
    }
    if let Some(seconds) = token.strip_suffix('s') {
        let value: f64 = seconds.parse().ok()?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        return Some((value * 1000.0).round() as u32);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{AnimationSpec, Iterations, parse_animation};
    use maglev_style::Easing;

    #[test]
    fn parses_spin_shorthand() {
        let spec = parse_animation("spin 800ms linear infinite").expect("valid shorthand");
        assert_eq!(
            spec,
            AnimationSpec {
                name: "spin".to_owned(),
                duration_ms: 800,
                easing: Easing::Linear,
                iterations: Iterations::Infinite,
                delay_ms: 0,
            }
        );
    }

    #[test]
    fn applies_defaults_and_seconds_delay() {
        let spec = parse_animation("fade 0.2s ease_out 2 100ms").expect("valid shorthand");
        assert_eq!(spec.duration_ms, 200);
        assert_eq!(spec.delay_ms, 100);
        assert_eq!(spec.easing, Easing::EaseOut);
        assert_eq!(spec.iterations, Iterations::Count(2));

        let defaults = parse_animation("pulse").expect("name only");
        assert_eq!(defaults.duration_ms, 300);
        assert_eq!(defaults.easing, Easing::Ease);
        assert_eq!(defaults.iterations, Iterations::Count(1));

        assert_eq!(parse_animation("spin 800ms wobble"), None);
        assert_eq!(parse_animation(""), None);
    }
}
