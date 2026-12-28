//! The movement command (§7).

use krobots_api::geom::Vec2;
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::maths;
use krobots_api::movement::MoveCommand;

/// Zero speed and zero turn.
pub(crate) const HOLD: MoveCommand = MoveCommand {
    target_speed: 0.0,
    turn: 0.0,
};

/// The scout's own movement figures, from its design (§2).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mover {
    pub top_speed: f64,
    pub acceleration: f64,
    pub turn_rate: f64,
}

/// §7: "`stop(x) = x + max(0, x − a) + max(0, x − 2a) + …`", evaluated "by
/// accumulating `x`, then repeatedly replacing the remaining speed with
/// `max(0, speed − a)` and accumulating it until it is zero, in that
/// order".
pub(crate) fn stop(x: f64, a: f64) -> f64 {
    let mut total = x;
    let mut speed = x;
    while speed > 0.0 {
        speed = maths::max(speed - a, 0.0);
        total += speed;
    }
    total
}

/// §7.4: the greatest `x` in `[0, min(vmax, v + a)]` with `stop(x) ≤ d`,
/// by the specified bisection.
pub(crate) fn target_speed(d: f64, v: f64, m: &Mover) -> f64 {
    let a = m.acceleration;
    let upper = maths::min(m.top_speed, v + a);
    if stop(upper, a) <= d {
        return upper;
    }
    let (mut lo, mut hi) = (0.0f64, upper);
    loop {
        let mid = lo + (hi - lo) * 0.5;
        if mid == lo || mid == hi {
            return lo;
        }
        if stop(mid, a) <= d {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

/// The command toward aim point `aim` (§7).
pub(crate) fn toward(centre: Vec2, heading: f64, speed: f64, aim: Vec2, m: &Mover) -> MoveCommand {
    // "If `A` coincides with the scout's centre, command zero speed and
    // zero turn."
    let Some(h) = heading_to(centre, aim) else {
        return HOLD;
    };
    let d = centre.dist(aim);
    let delta = signed_turn(heading, h);
    let turn = maths::clamp(delta, -m.turn_rate, m.turn_rate);
    if delta.abs() > m.turn_rate {
        return MoveCommand {
            target_speed: 0.0,
            turn,
        };
    }
    MoveCommand {
        target_speed: target_speed(d, speed, m),
        turn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: Mover = Mover {
        top_speed: 2.0,
        acceleration: 0.5,
        turn_rate: 0.3,
    };

    #[test]
    fn stop_sums_the_braking_run() {
        assert_eq!(stop(0.0, 0.5), 0.0);
        assert_eq!(stop(2.0, 0.5), 2.0 + 1.5 + 1.0 + 0.5);
        assert_eq!(stop(0.7, 0.5), 0.7 + 0.2);
    }

    /// The bisection returns the greatest permitted speed: the next float
    /// up is forbidden, and it never exceeds the upper candidate.
    #[test]
    fn the_target_speed_is_the_greatest_permitted() {
        for d in [0.0, 0.1, 0.9, 1.0, 3.3, 5.0, 4.999, 100.0] {
            for v in [0.0, 0.3, 1.0, 2.0] {
                let x = target_speed(d, v, &M);
                let upper = maths::min(M.top_speed, v + M.acceleration);
                assert!(x >= 0.0 && x <= upper && stop(x, 0.5) <= d, "{d} {v} {x}");
                if x < upper {
                    let up = f64::from_bits(x.to_bits() + 1);
                    assert!(stop(up, 0.5) > d, "{d} {v} {x}");
                }
            }
        }
        assert_eq!(target_speed(100.0, 2.0, &M), 2.0);
        assert_eq!(target_speed(0.0, 2.0, &M), 0.0);
    }

    #[test]
    fn a_sharp_turn_stops_and_turns_at_the_limit() {
        let c = toward(Vec2::new(0.0, 0.0), 0.0, 1.0, Vec2::new(0.0, -10.0), &M);
        assert_eq!(c.target_speed, 0.0);
        assert_eq!(c.turn, 0.3);
        let c = toward(Vec2::new(0.0, 0.0), 0.0, 1.0, Vec2::new(10.0, 0.0), &M);
        assert_eq!((c.target_speed, c.turn), (1.5, 0.0));
        assert_eq!(
            toward(Vec2::new(1.0, 1.0), 0.0, 1.0, Vec2::new(1.0, 1.0), &M),
            HOLD
        );
    }
}
