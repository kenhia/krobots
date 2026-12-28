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
///
/// A heading already in `[−π, π)` comes back exactly as given. Any other
/// is reduced modulo `2π` into `[0, 2π)` first and then moved down a whole
/// turn if it is at least `π`, so exactly `+π` becomes `−π` (sprint 006
/// checkpoint 1, H4: adding `π` before reducing, as this did before,
/// rounded at the seam, returning `+π` or turning the wrong way for
/// headings an ulp inside it).
pub fn wrap_heading(h: f64) -> f64 {
    if (-PI..PI).contains(&h) {
        return h;
    }
    let mut r = h.rem_euclid(TAU);
    // The remainder is exact, but adding the modulus back to a tiny
    // negative one can round up to the modulus itself.
    if r >= TAU {
        r = 0.0;
    }
    if r >= PI {
        // Exact (Sterbenz): r and 2π are within a factor of two.
        r - TAU
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up(x: f64) -> f64 {
        f64::from_bits(if x >= 0.0 {
            x.to_bits() + 1
        } else {
            x.to_bits() - 1
        })
    }

    fn down(x: f64) -> f64 {
        -up(-x)
    }

    /// Astra's cases (H4), with `e = 2⁻⁵¹`, one ulp of π.
    #[test]
    fn the_half_turn_seam_wraps_exactly() {
        let e = 1.0 / (1u64 << 51) as f64;
        assert_eq!(down(PI), PI - e);
        // signed_turn(0, π − e) is wrap_heading(π − e).
        assert_eq!(wrap_heading(PI - e), PI - e);
        // signed_turn(e, −π) is wrap_heading(−π − e).
        assert_eq!(wrap_heading(-PI - e), PI - e);
    }

    #[test]
    fn either_side_of_both_endpoints() {
        // −π: itself, just inside, and just outside (wraps to just below π).
        assert_eq!(wrap_heading(-PI), -PI);
        assert_eq!(wrap_heading(up(-PI)), up(-PI));
        let below = wrap_heading(down(-PI));
        assert!((-PI..PI).contains(&below) && below > PI - 1e-9);
        // +π: excluded, so it maps to −π; just inside stays; just outside
        // wraps to just above −π.
        assert_eq!(wrap_heading(PI), -PI);
        assert_eq!(wrap_heading(down(PI)), down(PI));
        let above = wrap_heading(up(PI));
        assert!((-PI..PI).contains(&above) && above < -PI + 1e-9);
    }

    #[test]
    fn whole_turns_and_ordinary_headings() {
        assert_eq!(wrap_heading(0.0), 0.0);
        assert_eq!(wrap_heading(1.0), 1.0);
        assert_eq!(wrap_heading(-1.0), -1.0);
        assert_eq!(wrap_heading(TAU), 0.0);
        assert_eq!(wrap_heading(3.0 * PI), -PI);
        assert!((wrap_heading(1.0 + TAU) - 1.0).abs() < 1e-15);
        assert!((wrap_heading(-1.0 - 2.0 * TAU) + 1.0).abs() < 1e-15);
        // A tiny negative heading outside nothing: it is in range.
        assert_eq!(wrap_heading(-1e-300), -1e-300);
        for k in -40..40 {
            let h = f64::from(k) * 0.37;
            let w = wrap_heading(h);
            assert!((-PI..PI).contains(&w), "{h} -> {w}");
            let turns = (h - w) / TAU;
            assert!((turns - turns.round()).abs() < 1e-12, "{h} -> {w}");
        }
    }
}
