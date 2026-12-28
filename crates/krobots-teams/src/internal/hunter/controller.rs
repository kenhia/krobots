//! Hunter's one controller, used for every unit on the roster.
//!
//! Every Hunter unit reads the same team picture and runs the same rule for
//! where to go ([`quarry`]), so the team moves as a pack. The coach
//! (`coach.rs`) adds what shared information cannot: one focus target for
//! the whole pack, a waypoint to head for before there is any evidence of
//! the enemy, and which units fall back. This controller reads that from
//! its standing order ([`Plan::of`]).

use krobots_api::geom::Vec2;
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::maths;
use krobots_api::movement::MoveCommand;
use krobots_api::orders::{mode, Order, Target};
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
/// A unit holding a waypoint stops within this distance of it, m.
const HOLD_RADIUS: f64 = 10.0;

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
/// picture and its order every tick, so the only memory is for getting
/// unstuck.
pub(super) struct HunterUnit {
    /// Ticks it has spent at near-zero speed when it meant to move.
    pub(super) stuck: u32,
    /// Ticks of backing out still to run; nonzero means it is escaping.
    pub(super) escape: u32,
    /// Which way it turns while backing out: drawn from its own random
    /// stream when it decides it is stuck, so two units jammed against
    /// each other are unlikely to turn into each other again.
    pub(super) escape_left: bool,
}

/// What the unit's standing order asks of it, as Hunter reads it. The
/// named modes describe intent and the controller decides how to carry it
/// out (ref-10 §6); this is Hunter's reading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Plan {
    /// Hunt the best evidence of the enemy, the waypoint when there is
    /// none, and stop to fight inside reach. `ATTACK`; the target, if it is
    /// an enemy contact, is shot first.
    Hunt { waypoint: Vec2, focus: Option<u32> },
    /// As `Hunt`, but never stop to fight. `SCOUT`.
    Scout { waypoint: Vec2 },
    /// Go to the waypoint without stopping to fight; shoot on the way.
    /// `RETREAT`.
    Retreat { waypoint: Vec2 },
    /// Go to the waypoint and stay there, fighting anything in reach.
    /// `HOLD`, the default order, and every mode Hunter does not use.
    Hold { waypoint: Vec2 },
}

impl Plan {
    pub(super) fn of(view: &View) -> Self {
        match *view.order {
            Order::Unit(o) => match o.mode {
                mode::ATTACK => Plan::Hunt {
                    waypoint: o.waypoint,
                    focus: match o.target {
                        Some(Target::Enemy(c)) => Some(c.0),
                        _ => None,
                    },
                },
                mode::SCOUT => Plan::Scout {
                    waypoint: o.waypoint,
                },
                mode::RETREAT => Plan::Retreat {
                    waypoint: o.waypoint,
                },
                _ => Plan::Hold {
                    waypoint: o.waypoint,
                },
            },
            // Scout orders go only to XS spec scouts, which run the
            // league's fixed controller, never this one (ruleset §3.2
            // T17); were one to arrive, it would hold at its pad.
            Order::Scout(_) => Plan::Hold {
                waypoint: view.me.pad,
            },
        }
    }

    fn focus(self) -> Option<u32> {
        match self {
            Plan::Hunt { focus, .. } => focus,
            _ => None,
        }
    }
}

/// Contacts seen this tick that are not disabled: the coach's focus first,
/// then active ones before stunned, each group nearest first.
///
/// Active before stunned because a stunned unit cannot shoot back. The last
/// tie-break, the contact number, makes the order total: two contacts at
/// exactly the same distance must still come out in the same order on
/// every machine, or a replay would diverge.
fn targets<'a>(view: &'a View, from: Vec2) -> Vec<&'a Observation> {
    let focus = Plan::of(view).focus();
    let mut v: Vec<&Observation> = view
        .picture
        .contacts
        .iter()
        .filter(|o| o.tick == view.tick && !matches!(o.state, UnitState::Disabled))
        .collect();
    v.sort_by(|a, b| {
        let stunned = |o: &Observation| matches!(o.state, UnitState::Stunned);
        let other = |o: &Observation| Some(o.contact.0) != focus;
        other(a)
            .cmp(&other(b))
            .then(stunned(a).cmp(&stunned(b)))
            .then(from.dist(a.pos).total_cmp(&from.dist(b.pos)))
            .then(a.contact.0.cmp(&b.contact.0))
    });
    v
}

/// Where a hunting unit is going: the best evidence of an enemy it holds,
/// best first.
///
/// 1. an enemy seen this tick, the best target (the coach's focus first);
/// 2. the newest firing reveal no older than [`REVEAL_MEMORY`] (an enemy
///    that fired gave its position away);
/// 3. the nearest cell of the latest arena broadcast holding an enemy team;
/// 4. the coach's waypoint.
fn quarry(view: &View, waypoint: Vec2) -> Vec2 {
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
        // api works out a cell's centre.
        if let Some(c) = b
            .teams
            .iter()
            // Label 0 is always the team's own.
            .filter(|(label, _)| *label != TeamLabel(0))
            .flat_map(|(_, cells)| cells.iter())
            .map(|c| c.centre(arena.width, arena.height))
            .min_by(|a, c| me.dist(*a).total_cmp(&me.dist(*c)))
        {
            return c;
        }
    }
    waypoint
}

impl Controller for HunterUnit {
    /// Every field changes what the unit does next, so all are declared,
    /// the direction it drew included (ref-10 §6: retained state from
    /// draws is declared for replay).
    fn replay_state(&self) -> Vec<u64> {
        vec![
            u64::from(self.stuck),
            u64::from(self.escape),
            u64::from(self.escape_left),
        ]
    }

    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        let me = view.me;
        let spec = view.spec;
        // Backing out of a jam: reverse and turn, the way it drew.
        if self.escape > 0 {
            self.escape -= 1;
            return MoveCommand {
                target_speed: -spec.reverse_speed,
                turn: if self.escape_left {
                    spec.turn_rate
                } else {
                    -spec.turn_rate
                },
            };
        }
        let plan = Plan::of(view);
        let (target, may_stop) = match plan {
            Plan::Hunt { waypoint, .. } => (quarry(view, waypoint), true),
            Plan::Scout { waypoint } => (quarry(view, waypoint), false),
            Plan::Retreat { waypoint } => (waypoint, false),
            Plan::Hold { waypoint } => (waypoint, true),
        };
        // The unit's longest reach: its longest beam range or lob range.
        let reach = spec
            .emitters
            .iter()
            .map(|e| match e {
                Emitter::Beam(_, b) => b.range,
                Emitter::Lob(_, l) => l.max_range,
            })
            .fold(0.0, maths::max);
        // Fighting means an enemy is in sight and the quarry is well inside
        // reach. An unarmed unit has no reach (hence `max(1.0)`), so it
        // never stops to fight; it keeps closing in, which is how it scouts.
        let seen = targets(view, me.pos);
        let fighting = may_stop
            && seen
                .first()
                .is_some_and(|o| me.pos.dist(o.pos) <= FIGHT_FRACTION * maths::max(reach, 1.0));
        // A holding unit at its waypoint has arrived; staying put is not
        // being stuck.
        let holding = matches!(plan, Plan::Hold { .. }) && me.pos.dist(target) <= HOLD_RADIUS;
        // A fighting unit faces what it fights.
        let target = if fighting { seen[0].pos } else { target };
        // Standing still on purpose to fight is not being stuck.
        if !fighting && !holding && me.speed.abs() < 0.05 && !me.protected {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        if self.stuck >= STUCK_TICKS {
            self.stuck = 0;
            self.escape = ESCAPE_TICKS;
            // A coin from its own stream: which way to turn.
            self.escape_left = draws.unit_f64() < 0.5;
        }
        // Forward is (cos θ, −sin θ): y grows down the screen; the api's
        // `heading_to` and `signed_turn` hold that convention.
        let turn = heading_to(me.pos, target).map_or(0.0, |h| signed_turn(me.heading, h));
        // A fighting unit stops but keeps turning to face its quarry.
        let speed = if fighting || holding {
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
            let unit = maths::max(len, 1e-9);
            mates.iter().any(|&m| {
                let along = (m - me).dot(line) / unit;
                along > 0.0 && along < len && {
                    let off = (m - me).len();
                    maths::max(off * off - along * along, 0.0).sqrt() < LINE_CLEARANCE
                }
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
                    .and_then(|o| heading_to(me, o.pos))
                    .map(|h| FireRequest::beam(n, h)),
                Emitter::Lob(_, l) => {
                    let ok = |p: Vec2| {
                        let d = me.dist(p);
                        d >= l.min_range + LOB_MARGIN && d <= l.max_range - LOB_MARGIN
                    };
                    // Lead a seen target by its velocity over the flight;
                    // otherwise lob at a fresh reveal, unseen. It does not
                    // check whether a teammate is near the landing point,
                    // although a lob's blast tags teammates too.
                    // A led lob names the contact it is aimed at (the
                    // targeting annotation, recorded only: ref-10 §9.6
                    // T20); a lob at a reveal names none.
                    let led = seen
                        .iter()
                        .map(|o| (o.pos + o.velocity * f64::from(l.flight), Some(o.contact)))
                        .find(|(p, _)| ok(*p));
                    led.or(fresh_reveal.filter(|p| ok(*p)).map(|p| (p, None)))
                        .map(|(p, target)| FireRequest {
                            emitter: n,
                            aim: Aim::Point(p),
                            target,
                        })
                }
            })
            .collect()
    }
}
