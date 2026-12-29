/// Scroll physics parameters (SPEC §9.5). Windows default: inertial momentum
/// on, no rubber-band overscroll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollPhysics {
    pub momentum: bool,
    /// Exponential decay rate in 1/s while coasting.
    pub friction_per_second: f32,
}

impl Default for ScrollPhysics {
    fn default() -> Self {
        Self {
            momentum: true,
            friction_per_second: 5.0,
        }
    }
}

/// Decays a scroll velocity for one frame of `dt_s` seconds.
pub fn decay_velocity(velocity: f32, physics: &ScrollPhysics, dt_s: f32) -> f32 {
    if !physics.momentum || dt_s <= 0.0 {
        return 0.0;
    }
    velocity * (-physics.friction_per_second * dt_s).exp()
}

#[cfg(test)]
mod tests {
    use super::{ScrollPhysics, decay_velocity};

    #[test]
    fn velocity_decays_and_zero_without_momentum() {
        let physics = ScrollPhysics::default();
        let next = decay_velocity(1000.0, &physics, 1.0 / 60.0);
        assert!(next < 1000.0);
        assert!(next > 900.0);
        assert_eq!(
            decay_velocity(
                1000.0,
                &ScrollPhysics {
                    momentum: false,
                    ..physics
                },
                1.0 / 60.0
            ),
            0.0
        );
    }
}
