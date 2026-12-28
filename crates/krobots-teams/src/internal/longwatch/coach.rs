//! Longwatch's coach: it runs the scouts, which take orders from nobody
//! else. On tick 0 it fans them out in front of the gate; from tick 160 it
//! keeps them watching what has been found and searching for the rest.
//!
//! It gives the battery and the guards one order, the opening's, and then
//! leaves them alone. Steering them from here was tried and did not help:
//! they hold the same picture as the coach and act on it every tick.

use super::sight::{role, unit, Role, Sight};
use krobots_api::catalogue::SizeClass;
use krobots_api::geom::Vec2;
use krobots_api::maths;
use krobots_api::orders::{mode, Order, ScoutOrder, UnitOrder};
use krobots_api::program::{Coach, CoachSetup, CoachView};
use krobots_api::random::Draws;

/// The opening screen's distance from the gate, m.
const SCREEN: f64 = 480.0;
/// The opening screen's half width, radians.
const FAN: f64 = 1.1;
/// The screen is left to reach its places until this tick.
const SETTLED: u32 = 160;
/// How far from an enemy a scout watches it, m: outside the 160 m it keeps
/// clear of, inside the 200 m it sees.
const WATCH: f64 = 178.0;
/// Enemies this close together need only one group of watchers, m.
const CLUSTER: f64 = 130.0;
/// Side of a square of the search map, m.
const SQUARE: f64 = 100.0;
/// A search square counts as seen when a scout is this near its centre, m.
const SEEN: f64 = 140.0;
/// How far apart searching scouts are sent, m.
const APART: f64 = 250.0;

pub(super) struct LongwatchCoach {
    cols: usize,
    /// When each square of the field was last searched.
    searched: Vec<u32>,
}

impl LongwatchCoach {
    pub(super) fn new(setup: &CoachSetup) -> Self {
        let cols = (setup.arena.width / SQUARE).ceil() as usize;
        let rows = (setup.arena.height / SQUARE).ceil() as usize;
        Self {
            cols,
            searched: vec![0; cols * rows],
        }
    }

    /// The middle of search square `k`. On a field whose sides are not whole
    /// squares the last one may hang over the edge, so callers that send
    /// someone there keep it inside.
    fn square(&self, k: usize) -> Vec2 {
        Vec2::new(
            ((k % self.cols) as f64 + 0.5) * SQUARE,
            ((k / self.cols) as f64 + 0.5) * SQUARE,
        )
    }

    /// The opening: a fan of scouts across the way in.
    fn screen(&self, sight: &Sight, slots: &mut [Option<Order>]) {
        let scouts: Vec<usize> = (0..sight.roster.len())
            .filter(|&k| role(&sight.roster[k].spec) == Role::Scout)
            .collect();
        let gate = sight.arena.gate.centre();
        for (n, &k) in scouts.iter().enumerate() {
            let part = if scouts.len() > 1 {
                2.0 * n as f64 / (scouts.len() as f64 - 1.0) - 1.0
            } else {
                0.0
            };
            let out = Vec2::from_heading(sight.arena.inward + part * FAN);
            let to = sight.inside(gate + out * SCREEN, 60.0);
            slots[k] = Some(Order::Scout(ScoutOrder::go_to(to)));
        }
    }

    /// Where the scouts should be: watching what has been found, from more
    /// than one side; the rest searching what has gone longest unseen.
    fn watch(&mut self, sight: &Sight, view: &CoachView, slots: &mut [Option<Order>]) {
        let mut free = sight.active(Role::Scout);
        for k in 0..self.searched.len() {
            let at = self.square(k);
            if free.iter().any(|(_, p)| p.dist(at) < SEEN) {
                self.searched[k] = view.tick;
            }
        }
        let middle = sight.middle();
        let mut found: Vec<Vec2> = Vec::new();
        let mut foes: Vec<_> = sight
            .recent(200)
            .filter(|o| o.size != SizeClass::XS)
            .collect();
        foes.sort_by(|a, b| {
            middle
                .dist(a.pos)
                .total_cmp(&middle.dist(b.pos))
                .then(a.contact.cmp(&b.contact))
        });
        for o in foes {
            if found.iter().all(|p| p.dist(o.pos) > CLUSTER) {
                found.push(o.pos);
            }
        }
        let mut posts: Vec<Vec2> = Vec::new();
        for side in [0.6, -0.9] {
            for p in &found {
                let back = unit(middle - *p, -sight.inward());
                let (s, c) = (maths::sin(side), maths::cos(side));
                let turned = Vec2::new(back.x * c - back.y * s, back.x * s + back.y * c);
                posts.push(sight.inside(*p + turned * WATCH, 20.0));
            }
        }
        for p in posts {
            // Keep one scout searching while there is more than one.
            if free.is_empty() || (free.len() == 1 && found.len() < 2) {
                break;
            }
            send(take_nearest(&mut free, p), p, view, slots);
        }
        let mut sent: Vec<Vec2> = Vec::new();
        while !free.is_empty() {
            let mut best: Option<(f64, usize, usize)> = None;
            for (n, (_, from)) in free.iter().enumerate() {
                for k in 0..self.searched.len() {
                    let at = self.square(k);
                    if sent.iter().any(|p| p.dist(at) < APART) {
                        continue;
                    }
                    let idle = f64::from(view.tick - self.searched[k]);
                    let v = maths::min(idle, 1500.0) - 1.2 * from.dist(at);
                    if best.is_none_or(|(b, ..)| v > b) {
                        best = Some((v, n, k));
                    }
                }
            }
            let Some((_, n, k)) = best else {
                break;
            };
            let at = sight.inside(self.square(k), 20.0);
            sent.push(at);
            let (who, _) = free.remove(n);
            send(who, at, view, slots);
        }
    }
}

/// Takes the unit nearest `p` out of `free`.
fn take_nearest(free: &mut Vec<(usize, Vec2)>, p: Vec2) -> usize {
    let mut best = 0;
    for n in 1..free.len() {
        if free[n].1.dist(p) < free[best].1.dist(p) {
            best = n;
        }
    }
    free.remove(best).0
}

/// Sends scout `k` to `to` unless it is already going near enough there.
fn send(k: usize, to: Vec2, view: &CoachView, slots: &mut [Option<Order>]) {
    if let Order::Scout(ScoutOrder::GoTo { point, .. }) = view.orders[k] {
        if point.dist(to) < 15.0 {
            return;
        }
    }
    slots[k] = Some(Order::Scout(ScoutOrder::go_to(to)));
}

impl Coach for LongwatchCoach {
    fn orders(&mut self, view: &CoachView, slots: &mut [Option<Order>], _: &mut dyn Draws) {
        let sight = Sight::from(view);
        if view.tick == 0 {
            self.screen(&sight, slots);
            let go = Order::Unit(UnitOrder::new(mode::ATTACK, sight.staging()));
            for (k, e) in view.roster.iter().enumerate() {
                if role(&e.spec) != Role::Scout {
                    slots[k] = Some(go);
                }
            }
            return;
        }
        // The screen gets to its places before anyone is moved.
        if view.tick >= SETTLED {
            self.watch(&sight, view, slots);
        }
    }

    fn replay_state(&self) -> Vec<u64> {
        self.searched.iter().map(|t| u64::from(*t)).collect()
    }
}
