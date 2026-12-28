//! A program's private random stream (ref-10 §6, "Randomness for team
//! programs", agreed after Ken's question on T13).
//!
//! "The simulator supplies one private deterministic random stream to each
//! coach and each team-written unit controller. Programs may use their
//! streams from their first execution, including tick 0. Use is optional."
//!
//! A program reaches its stream only as the `draws` argument of a call:
//! [`crate::program::Coach::orders`], [`crate::program::Controller::command`]
//! and [`crate::program::Controller::fire`]. It is borrowed for that call
//! and cannot be kept, cloned, printed, seeded, reset or pointed at another
//! stream: this trait has no other operation. The simulator implements it;
//! its keys, counters and generator are in the simulator and nothing here
//! reaches them.
//!
//! "Each operation consumes exactly one draw from that program's stream.
//! [...] Only draws advance a stream. The passage of ticks, waiting for
//! deployment, stun and reboot do not advance or reset it. A rebooted
//! controller continues its existing stream. Each segment begins with
//! fresh streams." The two portions of a controller's command, `command`
//! then `fire`, draw from the same stream in that order. Every draw is
//! recorded in the result, for replay and review, and never shown to any
//! team during play (ruleset v11 §10.3, Ken, 2026-12-19).
//!
//! A draw is private to the program drawing it: "It is not an observation,
//! a friendly report or an entry in the team picture. A program may use a
//! draw in any decision it is otherwise permitted to make" (ruleset v11
//! §6.2). Any state a program keeps from its draws, such as a generator of
//! its own seeded from one, is private state it declares for replay.

/// A borrowed private random stream.
pub trait Draws {
    /// One uniform unsigned 64-bit integer. Consumes one draw.
    fn next_u64(&mut self) -> u64;

    /// One value in `[0, 1)`: "the upper 53 bits of one such integer"
    /// divided by `2^53`. Consumes one draw. Zero is possible; one is not.
    fn unit_f64(&mut self) -> f64;
}

/// The conversion [`Draws::unit_f64`] applies to a 64-bit draw: its upper
/// 53 bits divided by `2^53`, exactly.
pub fn unit_interval(word: u64) -> f64 {
    (word >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_interval_includes_zero_and_excludes_one() {
        assert_eq!(unit_interval(0), 0.0);
        assert_eq!(unit_interval((1 << 11) - 1), 0.0);
        assert_eq!(unit_interval(1 << 11), 1.0 / (1u64 << 53) as f64);
        assert_eq!(unit_interval(u64::MAX), 1.0 - 1.0 / (1u64 << 53) as f64);
        assert!(unit_interval(u64::MAX) < 1.0);
        assert_eq!(unit_interval(1 << 63), 0.5);
    }
}
