//! What a controller commands each tick, and the heading convention it
//! steers by (ref-6 §1, §5, §6).

use std::f64::consts::{PI, TAU};

/// A movement command (ref-6 §5, §6 "one movement command").
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct MoveCommand {
    /// Target speed, m/tick; negative for reverse.
    pub target_speed: f64,
    /// Turn this tick, radians; positive is anticlockwise on screen.
    pub turn: f64,
}

impl MoveCommand {
    /// The command if both figures are finite; otherwise zero target speed
    /// and zero turn, and `true` for a controller fault. An engine safety
    /// convention, not a rule (checkpoint 2 review M6): one controller's
    /// bad arithmetic must not put a NaN into the shared simulation.
    pub fn sanitized(self) -> (Self, bool) {
        if self.target_speed.is_finite() && self.turn.is_finite() {
            (self, false)
        } else {
            (Self::default(), true)
        }
    }
}

/// Wraps a heading into `[−π, π)`.
pub fn wrap_heading(h: f64) -> f64 {
    (h + PI).rem_euclid(TAU) - PI
}
