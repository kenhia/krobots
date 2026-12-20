//! Hunter's coach: one decision for the whole team every coach call, sent
//! to each group of units as their standing orders.
//!
//! - **The opening** (tick 0) is a random choice: approach the middle of
//!   the field straight on, or by its upper or lower half. One draw from
//!   the coach's own stream picks it, so the team does not open the same
//!   way in every segment, and a replay of the segment opens the same way
//!   again (ref-10 §6, "Randomness for team programs").
//! - **Groups** ([`Group`]): the pack (armed units), the spotters (unarmed
//!   units that are not XS spec scouts), the scouts (XS spec scouts, which
//!   take a different kind of order) and the reserve (units badly hurt).
//! - **Every call:** pick one focus, the best enemy the team sees now, and
//!   one waypoint, the best evidence of the enemy (the same ladder as the
//!   controllers' `quarry`, from the pack's middle rather than one unit),
//!   or the opening's point. The pack attacks the waypoint with the focus
//!   as its target, so every unit that can shoot it shoots the same enemy.
//!   Spotters scout towards the waypoint and scouts go to it. A unit down
//!   to a third of its integrity leaves the pack for the reserve, which
//!   retreats to the team's own gate; once it is back above that it
//!   rejoins.
//!
//! Orders are sent only where they change ([`Group::send_changed`]).

use super::group::Group;
use krobots_api::geom::Vec2;
use krobots_api::orders::{mode, Order, ScoutOrder, Target, UnitOrder};
use krobots_api::program::{Coach, CoachSetup, CoachView, FriendStatus};
use krobots_api::random::Draws;
use krobots_api::sensing::{Observation, TeamLabel, UnitState};
use krobots_api::unit::UnitKind;

/// A firing reveal older than this is no longer evidence (as the
/// controllers' `REVEAL_MEMORY`).
const REVEAL_MEMORY: u32 = 120;

/// The opening approaches: where the team heads before it has any
/// evidence of the enemy, as fractions of the field's width and height.
const OPENINGS: [(f64, f64); 3] = [(0.5, 0.5), (0.5, 0.25), (0.5, 0.75)];

/// Hunter's coach and its memory.
pub(super) struct HunterCoach {
    /// Which of [`OPENINGS`] it drew on tick 0.
    opening: usize,
    pack: Group,
    spotters: Group,
    scouts: Group,
    reserve: Group,
}

impl HunterCoach {
    /// Sorts the roster into groups. Construction is deterministic from the
    /// setup; the opening is drawn on the first call, because construction
    /// has no random stream (ref-10 §6 T3).
    pub(super) fn new(setup: &CoachSetup) -> Self {
        let n = setup.roster.len();
        let (mut pack, mut spotters, mut scouts) = (Group::new(n), Group::new(n), Group::new(n));
        for e in setup.roster {
            if e.spec.kind == UnitKind::Scout {
                scouts.add(e.roster_index);
            } else if e.spec.emitters.is_empty() {
                spotters.add(e.roster_index);
            } else {
                pack.add(e.roster_index);
            }
        }
        Self {
            opening: 0,
            pack,
            spotters,
            scouts,
            reserve: Group::new(n),
        }
    }
}

/// Whether a unit with `ip` of `full` integrity is badly hurt.
fn hurt(ip: u32, full: u32) -> bool {
    3 * ip <= full
}

/// The best enemy seen this tick from `from`: active before stunned, then
/// nearest, then by contact number so the choice is the same on every
/// machine.
fn focus<'a>(view: &'a CoachView, from: Vec2) -> Option<&'a Observation> {
    view.picture
        .contacts
        .iter()
        .filter(|o| o.tick == view.tick && !matches!(o.state, UnitState::Disabled))
        .min_by(|a, b| {
            let stunned = |o: &Observation| matches!(o.state, UnitState::Stunned);
            stunned(a)
                .cmp(&stunned(b))
                .then(from.dist(a.pos).total_cmp(&from.dist(b.pos)))
                .then(a.contact.0.cmp(&b.contact.0))
        })
}

/// The best evidence of the enemy other than a sighting: the newest recent
/// firing reveal, else the nearest enemy cell of the latest broadcast.
fn evidence(view: &CoachView, from: Vec2) -> Option<Vec2> {
    if let Some(r) = view
        .picture
        .reveals
        .iter()
        .rfind(|r| view.tick.saturating_sub(r.tick) <= REVEAL_MEMORY)
    {
        return Some(r.pos);
    }
    let (w, h) = (view.arena.width, view.arena.height);
    view.picture.broadcasts.last().and_then(|b| {
        b.teams
            .iter()
            .filter(|(label, _)| *label != TeamLabel(0))
            .flat_map(|(_, cells)| cells.iter())
            .map(|c| c.centre(w, h))
            .min_by(|a, c| from.dist(*a).total_cmp(&from.dist(*c)))
    })
}

impl Coach for HunterCoach {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], draws: &mut dyn Draws) {
        let arena = view.arena;
        if view.tick == 0 {
            self.opening = (draws.next_u64() % OPENINGS.len() as u64) as usize;
        }
        // Move units between the pack and the reserve by how hurt they are.
        for r in view.team {
            let k = r.roster_index;
            let full = view.roster[k].spec.ip;
            if let FriendStatus::Active { ip, .. } = r.status {
                if self.pack.contains(k) && hurt(ip, full) {
                    self.pack.remove(k);
                    self.reserve.add(k);
                } else if self.reserve.contains(k) && !hurt(ip, full) {
                    self.reserve.remove(k);
                    self.pack.add(k);
                }
            }
        }
        // The pack's middle: its active members' mean position, or the
        // team's gate before any has deployed.
        let positions: Vec<Vec2> = view
            .team
            .iter()
            .filter(|r| self.pack.contains(r.roster_index))
            .filter_map(|r| match r.status {
                FriendStatus::Active { pos, .. } => Some(pos),
                _ => None,
            })
            .collect();
        let middle = if positions.is_empty() {
            arena.gate.centre()
        } else {
            positions.iter().fold(Vec2::default(), |a, p| a + *p) * (1.0 / positions.len() as f64)
        };
        let (fx, fy) = OPENINGS[self.opening];
        let seen = focus(view, middle);
        let waypoint = seen
            .map(|o| o.pos)
            .or_else(|| evidence(view, middle))
            .unwrap_or(Vec2::new(fx * arena.width, fy * arena.height));
        let attack = Order::Unit(UnitOrder {
            mode: mode::ATTACK,
            waypoint,
            target: seen.map(|o| Target::Enemy(o.contact)),
            data: [0; 4],
        });
        self.pack.send_changed(attack, view.orders, slots);
        let scout = Order::Unit(UnitOrder::new(mode::SCOUT, waypoint));
        self.spotters.send_changed(scout, view.orders, slots);
        let go = Order::Scout(ScoutOrder::go_to(waypoint));
        self.scouts.send_changed(go, view.orders, slots);
        let home = Order::Unit(UnitOrder::new(mode::RETREAT, arena.gate.centre()));
        self.reserve.send_changed(home, view.orders, slots);
    }

    /// The opening and the groups that change (the pack and the reserve)
    /// decide its future orders, so they are declared; the spotters and
    /// scouts are fixed by the roster.
    fn replay_state(&self) -> Vec<u64> {
        let mut v = vec![self.opening as u64];
        v.extend(self.pack.words());
        v.extend(self.reserve.words());
        v
    }
}
