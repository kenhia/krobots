//! Wanderer's one controller, used for every unit on the roster.
//!
//! Each tick the engine calls [`Controller::command`] and then
//! [`Controller::fire`] with the same [`View`]: the two calls together are
//! the unit's one command for the tick. Everything the unit knows is in that
//! view; everything it remembers between ticks is in this struct, and all of
//! it is declared in [`Controller::replay_state`].

use krobots_api::geom::Vec2;
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::movement::MoveCommand;
use krobots_api::program::{Aim, Controller, FireRequest, View};
use krobots_api::random::Draws;
use krobots_api::sensing::UnitState;
use krobots_api::unit::Emitter;

/// Waypoints as fractions of the field's width and height. Fractions, not
/// metres, because a controller is told the field's size (`view.arena`)
/// and not its layout: the same ring fits any field.
pub(super) const WAYPOINTS: [(f64, f64); 6] = [
    (0.25, 0.2),
    (0.5, 0.15),
    (0.8, 0.25),
    (0.75, 0.8),
    (0.5, 0.85),
    (0.2, 0.75),
];

/// Within this distance of a waypoint, a unit moves on to the next, m.
const ARRIVED: f64 = 40.0;
/// Ticks at near-zero speed before a unit decides it is stuck.
const STUCK_TICKS: u32 = 8;
/// Ticks it then spends backing and turning.
const ESCAPE_TICKS: u32 = 12;
/// How far inside a lob's range limits the team keeps its aim, m. The aim
/// is taken after this tick's movement, so an aim right at the limit can
/// fall outside it (ref-8 §4.6).
const LOB_MARGIN: f64 = 5.0;

/// One Wanderer unit's memory.
pub(super) struct WandererUnit {
    /// Never fire (the scripted demonstration).
    pub(super) holds_fire: bool,
    /// The waypoint it is heading for, an index into [`WAYPOINTS`].
    pub(super) next: usize,
    /// Ticks it has spent at near-zero speed.
    pub(super) stuck: u32,
    /// Ticks of backing out still to run; nonzero means it is escaping.
    pub(super) escape: u32,
}

impl Controller for WandererUnit {
    /// Every field above changes what the unit does next, so every field is
    /// here. Leave one out and two runs could agree on the state hash and
    /// still play differently (the replay contract on [`Controller`]).
    fn replay_state(&self) -> Vec<u64> {
        vec![
            u64::from(self.holds_fire),
            self.next as u64,
            u64::from(self.stuck),
            u64::from(self.escape),
        ]
    }

    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        let me = view.me;
        let spec = view.spec;
        // Backing out of a jam: reverse at full speed and turn. Even and odd
        // roster places turn opposite ways, so two units jammed against each
        // other do not turn into each other again.
        if self.escape > 0 {
            self.escape -= 1;
            let side = if me.roster_index.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: side * spec.turn_rate,
            };
        }
        // A unit under deployment protection may be held still on its pad,
        // which is not being stuck.
        if me.speed.abs() < 0.05 && !me.protected {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        if self.stuck >= STUCK_TICKS {
            self.stuck = 0;
            self.escape = ESCAPE_TICKS;
            // Give up on this waypoint: it may be behind the obstacle.
            self.next = (self.next + 1) % WAYPOINTS.len();
        }
        let arena = view.arena;
        let waypoint = |i: usize| {
            let (fx, fy) = WAYPOINTS[i];
            Vec2::new(fx * arena.width, fy * arena.height)
        };
        let mut target = waypoint(self.next);
        if me.pos.dist(target) < ARRIVED {
            self.next = (self.next + 1) % WAYPOINTS.len();
            target = waypoint(self.next);
        }
        // Once the team has found an enemy gate, half the team (the odd
        // roster places) heads for it; the other half keeps patrolling, so
        // the team keeps looking while it attacks.
        if let Some(g) = view.picture.gates.first() {
            if !me.roster_index.is_multiple_of(2) {
                target = g.area.centre();
            }
        }
        // Forward is (cos θ, −sin θ): y grows down the screen, so the
        // heading to a point is atan2(−dy, dx); the api's `heading_to` and
        // `signed_turn` hold that convention. Standing on the target, it
        // has no heading and does not turn.
        let turn = heading_to(me.pos, target).map_or(0.0, |h| signed_turn(me.heading, h));
        // Slow down for a sharp turn, so the unit does not swing wide.
        let speed = if turn.abs() > 1.0 {
            0.3 * spec.top_speed
        } else {
            spec.top_speed
        };
        MoveCommand {
            target_speed: speed,
            turn,
        }
    }

    fn fire(&mut self, view: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        if self.holds_fire {
            return Vec::new();
        }
        let me = view.me.pos;
        // Enemies seen this tick. The picture also keeps stale contacts,
        // with the tick they were last seen; shooting at those is shooting
        // at where an enemy used to be. Disabled units score nothing.
        let seen: Vec<Vec2> = view
            .picture
            .contacts
            .iter()
            .filter(|o| o.tick == view.tick)
            .filter(|o| !matches!(o.state, UnitState::Disabled))
            .map(|o| o.pos)
            .collect();
        // One request per emitter, in emitter order. It does not track
        // cooldowns or energy: a request the engine refuses costs nothing
        // and its result arrives next tick in `view.results`, which this
        // team never reads.
        view.spec
            .emitters
            .iter()
            .enumerate()
            .filter_map(|(n, e)| match e {
                // A beam at the nearest enemy seen this tick within range,
                // aimed at its centre as observed. It does not check for a
                // teammate in the line of fire.
                Emitter::Beam(_, b) => seen
                    .iter()
                    .filter(|p| me.dist(**p) <= b.range)
                    .min_by(|a, c| me.dist(**a).total_cmp(&me.dist(**c)))
                    .and_then(|p| heading_to(me, *p))
                    .map(|h| FireRequest::beam(n, h)),
                // A lob at the nearest enemy seen this tick that is
                // comfortably inside its range, so this tick's movement
                // does not carry it out (ref-8 §4.6). It aims where the
                // enemy is, not where it will be when the lob lands.
                Emitter::Lob(_, l) => seen
                    .iter()
                    .filter(|p| {
                        let d = me.dist(**p);
                        d >= l.min_range + LOB_MARGIN && d <= l.max_range - LOB_MARGIN
                    })
                    .min_by(|a, c| me.dist(**a).total_cmp(&me.dist(**c)))
                    .map(|p| FireRequest {
                        emitter: n,
                        aim: Aim::Point(*p),
                        target: None,
                    }),
            })
            .collect()
    }
}
