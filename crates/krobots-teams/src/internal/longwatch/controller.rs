//! Longwatch's controller, for every unit the team programs itself. What a
//! unit does follows from its design ([`Role`]).
//!
//! It is written to play a whole segment with no coach: under the default
//! order a unit leaves its gate, goes where the shared picture says the
//! enemy is, and fights. An order can say where to wait before
//! there is any evidence ([`staging`]); the coach's real work is the scouts.

use super::fire::{is_gun, Memory};
use super::nav::Nav;
use super::sight::{heading, role, unit, Role, Sight};
use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::helpers::signed_turn;
use krobots_api::maths;
use krobots_api::movement::MoveCommand;
use krobots_api::orders::{mode, Order};
use krobots_api::program::{Controller, FireRequest, View};
use krobots_api::random::Draws;
use krobots_api::sensing::{Observation, UnitState};
use krobots_api::unit::Emitter;
use std::f64::consts::FRAC_PI_2;

/// The battery closes up when the enemy is beyond this part of its range...
const TOO_FAR: f64 = 0.9;
/// ...to this part of it.
const STAND_OFF: f64 = 0.8;
/// The battery's and the guards' spacing, m: wider than any blast.
const GAP: f64 = 60.0;
/// How far in front of the battery the guards stand, m.
const AHEAD: f64 = 110.0;
/// How long a dodge lasts, ticks: less than a mortar bomb's flight.
const DODGE: u32 = 36;
/// A gun gives ground to an enemy nearer than this, m.
const CROWDED: f64 = 180.0;
/// Near enough to a place to be there, m.
const ARRIVED: f64 = 12.0;

/// One unit's memory.
#[derive(Clone, Debug, Default)]
pub(super) struct LongwatchUnit {
    nav: Nav,
    memory: Memory,
    /// Which way across the line to the enemy the last dodge went.
    back: bool,
    /// Ticks of dodging still to run.
    dodge: u32,
}

/// Where to wait until there is evidence of the enemy. `ATTACK` names the
/// place; under any other order, the default included, it is the usual one.
/// Everything after that a unit judges for itself.
pub(super) fn staging(view: &View) -> Vec2 {
    match *view.order {
        Order::Unit(o) if o.mode == mode::ATTACK => o.waypoint,
        _ => Sight::from(view).staging(),
    }
}

impl LongwatchUnit {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Goes to `to` and stays there, looking at `face`.
    fn take_post(
        &mut self,
        view: &View,
        to: Vec2,
        face: Vec2,
        draws: &mut dyn Draws,
    ) -> MoveCommand {
        if view.me.pos.dist(to) <= ARRIVED {
            self.nav.rest();
            // A gun needs no sensor's arc on the enemy: it stands side on,
            // ready to dodge, the other way each time.
            let side = match (is_gun(view), self.back) {
                (false, _) => 0.0,
                (true, true) => FRAC_PI_2,
                (true, false) => -FRAC_PI_2,
            };
            let to = heading(view.me.pos, face, view.me.heading) + side;
            return MoveCommand {
                target_speed: 0.0,
                turn: signed_turn(view.me.heading, to),
            };
        }
        self.nav.drive(view, to, 1.0, draws)
    }

    /// Gets out from under a lob. A shot heard last tick from lob range
    /// lands about forty ticks from now where this unit stood, or where it
    /// was heading: so it moves off, straight ahead so as to lose no time
    /// turning ([`LongwatchUnit::take_post`] has turned it side on already).
    fn dodged(&mut self, view: &View) -> Option<MoveCommand> {
        let me = view.me;
        if self.dodge == 0 && me.energy > 20.0 && self.memory.incoming(view, me.pos) {
            self.dodge = DODGE;
            self.back = !self.back;
        }
        if self.dodge == 0 {
            return None;
        }
        self.dodge -= 1;
        self.nav.rest();
        Some(MoveCommand {
            target_speed: view.spec.top_speed,
            turn: 0.0,
        })
    }

    fn gun(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        if let Some(go) = self.dodged(view) {
            return go;
        }
        let sight = Sight::from(view);
        let me = view.me.pos;
        // Too close to lob at, and close enough to be hit: give ground.
        if let Some(foe) = nearest(view, me, CROWDED) {
            let away = unit(me - foe.pos, -sight.inward());
            let to = sight.inside(me + away * 80.0, 25.0);
            return self.nav.drive(view, to, 1.0, draws);
        }
        let middle = sight.middle();
        let rank = sight.rank(view.me.roster_index);
        let quarry = sight.quarry(middle);
        let reach = view
            .spec
            .emitters
            .iter()
            .map(|e| match e {
                Emitter::Lob(_, l) => l.max_range,
                Emitter::Beam(..) => 0.0,
            })
            .fold(0.0, maths::max);
        match quarry {
            Some(q) => {
                if me.dist(q) <= TOO_FAR * reach {
                    self.take_post(view, me, q, draws)
                } else {
                    let to = sight.post(q, middle, STAND_OFF * reach, rank, GAP);
                    self.take_post(view, to, q, draws)
                }
            }
            None => {
                let p = staging(view);
                let ahead = p + sight.inward() * 100.0;
                let to = sight.post(ahead, p, 100.0, rank, GAP);
                self.take_post(view, to, ahead, draws)
            }
        }
    }

    fn guard(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        let sight = Sight::from(view);
        let middle = sight.middle();
        let rank = sight.rank(view.me.roster_index);
        if let Some(foe) = nearest(view, view.me.pos, 1.15 * beam_reach(view)) {
            return self.fight(view, foe);
        }
        let quarry = sight.quarry(middle);
        match quarry {
            Some(q) => {
                let seen = sight.recent(60).any(|o| o.size != SizeClass::XS);
                let depth = if seen {
                    maths::max(middle.dist(q) - AHEAD, 60.0)
                } else {
                    // Nobody sees the enemy: go and look.
                    60.0
                };
                let to = sight.post(q, middle, depth, rank, GAP);
                self.take_post(view, to, q, draws)
            }
            None => {
                let p = staging(view);
                let ahead = p + sight.inward() * 300.0;
                let to = sight.post(ahead, p, 300.0 - AHEAD, rank, GAP);
                self.take_post(view, to, ahead, draws)
            }
        }
    }

    /// Fights at a distance, never standing still: a beam is likelier to
    /// miss a target that crosses it. The hull stays within its sensor's
    /// arc of the enemy.
    fn fight(&mut self, view: &View, foe: &Observation) -> MoveCommand {
        self.nav.rest();
        let me = view.me;
        let reach = beam_reach(view);
        let d = me.pos.dist(foe.pos);
        let phase = (view.tick / 70 + me.roster_index as u32).is_multiple_of(2);
        let side = if phase { 0.85 } else { -0.85 };
        let to = heading(me.pos, foe.pos, me.heading) + side;
        let speed = if me.energy < 30.0 {
            0.0
        } else if d > 0.95 * reach {
            view.spec.top_speed
        } else if d < 0.7 * reach || (view.tick / 35).is_multiple_of(2) {
            -view.spec.reverse_speed
        } else {
            view.spec.top_speed
        };
        MoveCommand {
            target_speed: speed,
            turn: signed_turn(me.heading, to),
        }
    }

    fn spotter(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        let sight = Sight::from(view);
        let middle = sight.middle();
        let rank = sight.rank(view.me.roster_index);
        let (to, face) = match sight.quarry(middle) {
            Some(q) => (sight.post(q, middle, 200.0, rank, 120.0), q),
            None => {
                let p = staging(view);
                let ahead = p + sight.inward() * 300.0;
                (sight.post(ahead, p, 100.0, rank, 200.0), ahead)
            }
        };
        // Do not drive into an enemy: stop short and look.
        let close = sight
            .recent(20)
            .filter(|o| o.size != SizeClass::XS && matches!(o.state, UnitState::Active { .. }))
            .map(|o| o.pos)
            .min_by(|a, b| view.me.pos.dist(*a).total_cmp(&view.me.pos.dist(*b)));
        if let Some(p) = close.filter(|p| view.me.pos.dist(*p) < 190.0) {
            let away = unit(view.me.pos - p, -sight.inward());
            return self.take_post(
                view,
                sight.inside(view.me.pos + away * 60.0, 25.0),
                p,
                draws,
            );
        }
        self.take_post(view, to, face, draws)
    }
}

/// The unit's longest beam.
fn beam_reach(view: &View) -> f64 {
    view.spec
        .emitters
        .iter()
        .map(|e| match e {
            Emitter::Beam(_, b) => b.range,
            Emitter::Lob(..) => 0.0,
        })
        .fold(0.0, maths::max)
}

/// The nearest active enemy bigger than a scout seen lately within `reach`
/// of `from`.
fn nearest<'a>(view: &View<'a>, from: Vec2, reach: f64) -> Option<&'a Observation> {
    view.picture
        .contacts
        .iter()
        .filter(|o| {
            view.tick - o.tick <= 15
                && o.size != SizeClass::XS
                && matches!(o.state, UnitState::Active { .. })
                && from.dist(o.pos) <= reach
        })
        .min_by(|a, b| {
            from.dist(a.pos)
                .total_cmp(&from.dist(b.pos))
                .then(a.contact.cmp(&b.contact))
        })
}

impl Controller for LongwatchUnit {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        self.memory.update(view);
        match role(view.spec) {
            Role::Gun => self.gun(view, draws),
            Role::Guard => self.guard(view, draws),
            Role::Spotter | Role::Scout => self.spotter(view, draws),
        }
    }

    fn fire(&mut self, view: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        let mut shots = if is_gun(view) {
            self.memory.battery(view)
        } else {
            Vec::new()
        };
        shots.extend(self.memory.beams(view));
        shots
    }

    fn replay_state(&self) -> Vec<u64> {
        let mut v = self.nav.words();
        v.extend(self.memory.words());
        v.extend([u64::from(self.back), u64::from(self.dodge)]);
        v
    }
}
