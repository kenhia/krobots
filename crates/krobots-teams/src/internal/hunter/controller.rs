//! Hunter's one controller, used for every unit on the roster.
//!
//! Every Hunter unit reads the same team picture and runs the same rule for
//! where to go ([`quarry`]), so the team moves as a pack without any unit
//! telling another what to do. There is no coach yet; this is coordination
//! by shared information alone.

use krobots_api::geom::Vec2;
use krobots_api::movement::{wrap_heading, MoveCommand};
use krobots_api::program::{Aim, Controller, FireRequest, FriendStatus, View};
use krobots_api::random::Draws;
use krobots_api::sensing::{Observation, TeamLabel, UnitState};
use krobots_api::unit::Emitter;

/// A firing reveal older than this many ticks is no longer chased: the
/// enemy that fired has had time to move well away.
const REVEAL_MEMORY: u32 = 120;
/// Within this fraction of its longest weapon's reach a Hunter stops to
/// fight, so it stands off rather than driving into the enemy.
const FIGHT_FRACTION: f64 = 0.7;
/// A beam is held when a teammate's centre is this close to its line, m.
const LINE_CLEARANCE: f64 = 12.0;

// The next three have the same values as Wanderer's. They are copied rather
// than shared so that this folder reads, and can be copied, on its own.

/// Ticks at near-zero speed before a unit decides it is stuck.
const STUCK_TICKS: u32 = 8;
/// Ticks it then spends backing and turning.
const ESCAPE_TICKS: u32 = 12;
/// How far inside a lob's range limits the team keeps its aim, m (ref-8
/// §4.6: the aim is taken after this tick's movement).
const LOB_MARGIN: f64 = 5.0;

/// One Hunter unit's memory. Where to go is worked out afresh from the team
/// picture every tick, so the only memory is for getting unstuck.
pub(super) struct HunterUnit {
    /// Ticks it has spent at near-zero speed when it meant to move.
    pub(super) stuck: u32,
    /// Ticks of backing out still to run; nonzero means it is escaping.
    pub(super) escape: u32,
}

/// Contacts seen this tick that are not disabled, active ones first, each
/// group nearest first.
///
/// Active before stunned because a stunned unit cannot shoot back. The last
/// tie-break, the contact number, makes the order total: two contacts at
/// exactly the same distance must still come out in the same order on
/// every machine, or a replay would diverge.
fn targets<'a>(view: &'a View, from: Vec2) -> Vec<&'a Observation> {
    let mut v: Vec<&Observation> = view
        .picture
        .contacts
        .iter()
        .filter(|o| o.tick == view.tick && !matches!(o.state, UnitState::Disabled))
        .collect();
    v.sort_by(|a, b| {
        let stunned = |o: &Observation| matches!(o.state, UnitState::Stunned);
        stunned(a)
            .cmp(&stunned(b))
            .then(from.dist(a.pos).total_cmp(&from.dist(b.pos)))
            .then(a.contact.0.cmp(&b.contact.0))
    });
    v
}

/// Where the pack is going: the best evidence of an enemy it holds, best
/// first.
///
/// 1. an enemy seen this tick, the best target;
/// 2. the newest firing reveal no older than [`REVEAL_MEMORY`] (an enemy
///    that fired gave its position away);
/// 3. the nearest cell of the latest arena broadcast holding an enemy team;
/// 4. a known enemy gate;
/// 5. the middle of the field.
fn quarry(view: &View) -> Vec2 {
    let me = view.me.pos;
    if let Some(o) = targets(view, me).first() {
        return o.pos;
    }
    if let Some(r) = view
        .picture
        .reveals
        .iter()
        .rfind(|r| view.tick.saturating_sub(r.tick) <= REVEAL_MEMORY)
    {
        return r.pos;
    }
    let arena = view.arena;
    if let Some(b) = view.picture.broadcasts.last() {
        // The broadcast grid is four columns by four rows (ref-9 §2); the
        // interface gives the cell, so the team works out its centre.
        let centre = |row: u8, column: u8| {
            Vec2::new(
                (f64::from(column) + 0.5) * arena.width / 4.0,
                (f64::from(row) + 0.5) * arena.height / 4.0,
            )
        };
        if let Some(c) = b
            .teams
            .iter()
            // Label 0 is always the team's own.
            .filter(|(label, _)| *label != TeamLabel(0))
            .flat_map(|(_, cells)| cells.iter())
            .map(|c| centre(c.row, c.column))
            .min_by(|a, c| me.dist(*a).total_cmp(&me.dist(*c)))
        {
            return c;
        }
    }
    if let Some(g) = view.picture.gates.first() {
        return g.area.centre();
    }
    Vec2::new(arena.width / 2.0, arena.height / 2.0)
}

impl Controller for HunterUnit {
    /// Both fields change what the unit does next, so both are declared.
    fn replay_state(&self) -> Vec<u64> {
        vec![u64::from(self.stuck), u64::from(self.escape)]
    }

    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        let me = view.me;
        let spec = view.spec;
        // Backing out of a jam: reverse and turn. Unlike Wanderer every unit
        // turns the same way.
        if self.escape > 0 {
            self.escape -= 1;
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: -spec.turn_rate,
            };
        }
        let target = quarry(view);
        // The unit's longest reach: its longest beam range or lob range.
        let reach = spec
            .emitters
            .iter()
            .map(|e| match e {
                Emitter::Beam(_, b) => b.range,
                Emitter::Lob(_, l) => l.max_range,
            })
            .fold(0.0, f64::max);
        // Fighting means an enemy is in sight and the quarry is well inside
        // reach. An unarmed unit has no reach (hence `max(1.0)`), so it
        // never stops to fight; it keeps closing in, which is how it scouts.
        let fighting = !targets(view, me.pos).is_empty()
            && me.pos.dist(target) <= FIGHT_FRACTION * reach.max(1.0);
        // Standing still on purpose to fight is not being stuck.
        if !fighting && me.speed.abs() < 0.05 && !me.protected {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        if self.stuck >= STUCK_TICKS {
            self.stuck = 0;
            self.escape = ESCAPE_TICKS;
        }
        let d = target - me.pos;
        // Forward is (cos θ, −sin θ): y grows down the screen.
        let want = (-d.y).atan2(d.x);
        let turn = wrap_heading(want - me.heading);
        // A fighting unit stops but keeps turning to face its quarry.
        let speed = if fighting {
            0.0
        } else if turn.abs() > 1.0 {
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
        let me = view.me.pos;
        // Where the teammates were at their last report. Only active ones
        // report a position; a stunned or disabled teammate is left out,
        // although it may still be standing in the way.
        let mates: Vec<Vec2> = view
            .team
            .iter()
            .filter(|r| r.roster_index != view.me.roster_index)
            .filter_map(|r| match r.status {
                FriendStatus::Active { pos, .. } => Some(pos),
                _ => None,
            })
            .collect();
        // A teammate near the line and nearer than the target. A beam stops
        // at the first thing it meets, and a beam that meets a teammate
        // first is a beam foul, which costs the team score (ruleset §9.2).
        let blocked = |to: Vec2| {
            let line = to - me;
            let len = line.len();
            mates.iter().any(|&m| {
                let along = (m - me).dot(line) / len.max(1e-9);
                along > 0.0
                    && along < len
                    && ((m - me).len().powi(2) - along * along).max(0.0).sqrt() < LINE_CLEARANCE
            })
        };
        let seen = targets(view, me);
        // A firing reveal from this tick or the one before: an enemy that
        // fired where no Hunter can see it.
        let fresh_reveal = view
            .picture
            .reveals
            .iter()
            .rfind(|r| r.tick + 1 >= view.tick)
            .map(|r| r.pos);
        // One request per emitter, in emitter order; like Wanderer it does
        // not track cooldowns and never reads `view.results`.
        view.spec
            .emitters
            .iter()
            .enumerate()
            .filter_map(|(n, e)| match e {
                // A beam at the best target in range with a clear line.
                // Lobs are not held for teammates in the way: a lob flies
                // over units (ruleset §5.2).
                Emitter::Beam(_, b) => seen
                    .iter()
                    .find(|o| me.dist(o.pos) <= b.range && !blocked(o.pos))
                    .map(|o| FireRequest {
                        emitter: n,
                        aim: Aim::Heading((-(o.pos.y - me.y)).atan2(o.pos.x - me.x)),
                        target: None,
                    }),
                Emitter::Lob(_, l) => {
                    let ok = |p: Vec2| {
                        let d = me.dist(p);
                        d >= l.min_range + LOB_MARGIN && d <= l.max_range - LOB_MARGIN
                    };
                    // Lead a seen target by its velocity over the flight;
                    // otherwise lob at a fresh reveal, unseen. It does not
                    // check whether a teammate is near the landing point,
                    // although a lob's blast tags teammates too.
                    let led = seen
                        .iter()
                        .map(|o| o.pos + o.velocity * f64::from(l.flight))
                        .find(|p| ok(*p));
                    led.or(fresh_reveal.filter(|p| ok(*p)))
                        .map(|p| FireRequest {
                            emitter: n,
                            aim: Aim::Point(p),
                            target: None,
                        })
                }
            })
            .collect()
    }
}
