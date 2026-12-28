//! The XS spec scout's fixed controller, version [`VERSION`] (`scout-2`).
//!
//! A team that buys the XS spec scout buys this behaviour with it (ruleset
//! v11 §3.2, T17 [council]): "The simulator selects and constructs the
//! fixed controller for every XS spec scout, irrespective of the team
//! program or roster in which it appears. A team cannot replace, wrap,
//! initialize, parameterize or inspect that controller. Its only
//! team-program input beyond the ordinary controller observations is its
//! permitted scout order."
//!
//! It is ordinary controller code, written against `krobots-api` alone
//! (the crate has no other dependency), and receives exactly the [`View`] a
//! team-written controller receives. It draws from no random stream and
//! returns no firing requests (scout-2 §1).
//!
//! The specification is published beside this source (`SPECIFICATION.md`,
//! `scout-2`), word for word the council's text in
//! `sprints/planning/scout-controller/scout-controller.md`. Where the source
//! and the specification differ, that is a defect for the council to
//! settle, not a choice for the build.
//!
//! The modules follow the specification: [`world`] is §4 (what the scout
//! plans around), [`grid`] §5, [`plan`] §6 with the caches of §9,
//! [`motion`] §7, and this file §3, §8 and §9's state.

// Results are the same on every machine: the standard library's sines and
// their relatives are not, so `krobots_api::maths` replaces them (clippy.toml
// has the list). `forbid`, so that no `#[allow]` further in can lift it.
#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
#![forbid(unsafe_code)]

use krobots_api::geom::Vec2;
use krobots_api::helpers::{heading_to, signed_turn};
use krobots_api::movement::MoveCommand;
use krobots_api::orders::{Order, ScoutOrder};
use krobots_api::program::{Controller, FriendStatus, UnitSetup, View};
use krobots_api::random::Draws;
use std::f64::consts::FRAC_PI_2;

mod grid;
mod motion;
mod plan;
mod world;

use constants::{BLOCK_RADIUS, BLOCK_TICKS, CLEARANCE, STALL_TICKS, YIELD_TICKS};
use motion::{Mover, HOLD};
use plan::{Cache, Me, Planned, Route};
use world::World;

/// The released controller version, recorded with every result (§1
/// item 6): "Any subsequent change to released behaviour changes that
/// version." `scout-1` was released by sprint 007; `scout-2` (sprint 009)
/// leaves XS contacts out of the threat set (§4).
pub const VERSION: &str = "scout-2";

/// The fixed constants of `scout-2` (§2).
pub mod constants {
    /// `G`: navigation grid spacing, metres.
    pub const GRID: f64 = 10.0;
    /// `C`: planning clearance beyond the scout's own radius, metres.
    pub const CLEARANCE: f64 = 3.0;
    /// `K`: keep-away distance, metres (ref-11 §8.1).
    pub const KEEP_AWAY: f64 = 160.0;
    /// `AGE`: a threat's observation must satisfy `0 ≤ t − s < AGE` (T18).
    pub const AGE: u32 = 20;
    /// `ARRIVE`: arrival tolerance, metres.
    pub const ARRIVE: f64 = 0.5;
    /// `BLOCK_TICKS`: life of a temporary block.
    pub const BLOCK_TICKS: u32 = 60;
    /// `BLOCK_RADIUS`: radius of a temporary block, metres.
    pub const BLOCK_RADIUS: f64 = 3.0;
    /// `YIELD_TICKS`: how long a scout waits for a friend with right of
    /// way.
    pub const YIELD_TICKS: u32 = 10;
    /// `STALL_TICKS`: ticks without progress before the stall rule acts.
    pub const STALL_TICKS: u32 = 60;
    /// For geometric clearance only, a shortfall of at most this counts as
    /// equality (§2).
    pub const CLEARANCE_TOLERANCE: f64 = 1e-9;
}

/// A navigation grid node, `(row j, column i)` (§5): "Lowest node" means
/// lowest row, then lowest column, which is this type's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Node {
    /// Row `j`: the node's y is `G/2 + j·G`.
    pub row: u32,
    /// Column `i`: the node's x is `G/2 + i·G`.
    pub column: u32,
}

/// A temporary block (§8): a disc of radius `BLOCK_RADIUS`, a blocker on
/// `[t, t + BLOCK_TICKS)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempBlock {
    /// Its centre.
    pub centre: Vec2,
    /// The first tick it no longer blocks: `t + BLOCK_TICKS`.
    pub expires: u32,
}

/// The stall tracker (§8): what the progress is measured against, and the
/// lowest `cost(S)` seen with the tick it was first seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stall {
    /// The destination `D` it was tracking.
    pub destination: Vec2,
    /// The effective keep-away setting.
    pub keep_away: bool,
    /// The target node `T`.
    pub target: Node,
    /// The lowest `cost(S)` so far (integer path cost, §2).
    pub low_cost: u64,
    /// The tick of that low.
    pub low_tick: u32,
}

/// The scout's private state (§9): everything that can affect a future
/// command, all declared for replay. Deployment starts it empty; stun and
/// reboot keep it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoutState {
    /// The previous call's tick, and whether it asked for a positive speed.
    pub last_call: Option<(u32, bool)>,
    /// Each unexpired temporary block, in insertion order.
    pub blocks: Vec<TempBlock>,
    /// The tick a current yield ends (exclusive), if one is current.
    pub yield_end: Option<u32>,
    /// The tick the last yield began, if one ever has.
    pub last_yield_start: Option<u32>,
    /// The stall tracker, if tracking.
    pub stall: Option<Stall>,
}

impl ScoutState {
    /// The replay declaration (§9): "Absent state is represented
    /// explicitly. Coordinates are declared by their binary64 bits, ticks
    /// as integers, and block entries in insertion order with their count."
    ///
    /// Layout, in the order §9 lists the state: the previous call (`0`, or
    /// `1, tick, positive`); the block count, then each block's `x bits,
    /// y bits, expiry`; the yield end (`0`, or `1, tick`); the last yield
    /// start (`0`, or `1, tick`); the stall tracker (`0`, or `1, D.x bits,
    /// D.y bits, keep_away, row, column, low cost, low tick`).
    pub fn declare(&self) -> Vec<u64> {
        let mut w = Vec::with_capacity(16 + 3 * self.blocks.len());
        match self.last_call {
            None => w.push(0),
            Some((tick, positive)) => w.extend([1, u64::from(tick), u64::from(positive)]),
        }
        w.push(self.blocks.len() as u64);
        for b in &self.blocks {
            w.extend([
                b.centre.x.to_bits(),
                b.centre.y.to_bits(),
                u64::from(b.expires),
            ]);
        }
        for t in [self.yield_end, self.last_yield_start] {
            match t {
                None => w.push(0),
                Some(t) => w.extend([1, u64::from(t)]),
            }
        }
        match self.stall {
            None => w.push(0),
            Some(s) => w.extend([
                1,
                s.destination.x.to_bits(),
                s.destination.y.to_bits(),
                u64::from(s.keep_away),
                u64::from(s.target.row),
                u64::from(s.target.column),
                s.low_cost,
                u64::from(s.low_tick),
            ]),
        }
        w
    }
}

/// What the last call's plan chose, for inspection by tests and tools. It
/// is derived from the view and the declared state on every call, so it is
/// neither state nor declared (§9). Test support.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inspection {
    /// Whether the scout was in escape mode.
    pub escape: bool,
    /// The target node and `cost(S)` of a grid route; `None` for a direct
    /// route, no start node, or a call that did not plan (yielding).
    pub target: Option<(Node, u64)>,
    /// The aim point, if there was a route.
    pub aim: Option<Vec2>,
}

/// The fixed controller for one XS spec scout.
#[derive(Clone, Debug)]
pub struct ScoutController {
    state: ScoutState,
    /// The caches §9 permits, or `None` for the uncached reference the
    /// build compares against.
    cache: Option<Cache>,
    /// The last call's plan, as it was used.
    inspection: Inspection,
}

impl ScoutController {
    /// The controller for one scout, built by the simulator when the scout
    /// deploys (ref-10 §6 T3: "Each unit's controller is initialized once,
    /// on deployment"). It takes the same permitted static information a
    /// team's factory is given, and starts with empty state (§9).
    pub fn new(setup: &UnitSetup) -> Self {
        let _ = setup;
        Self {
            state: ScoutState::default(),
            cache: Some(Cache::default()),
            inspection: Inspection::default(),
        }
    }

    /// An uncached controller resumed from a declared state: the state a
    /// replay restores. Its next call is the call a controller holding
    /// `state` would make. Test support.
    #[doc(hidden)]
    pub fn resumed(setup: &UnitSetup, state: ScoutState) -> Self {
        Self {
            state,
            ..Self::uncached(setup)
        }
    }

    /// What the last call's plan chose. Test support.
    #[doc(hidden)]
    pub fn inspection(&self) -> Inspection {
        self.inspection
    }

    /// The same controller without its caches: every call evaluated afresh
    /// from the view and the state of §9. Its commands and declarations
    /// are the cached controller's (§9: "The build compares the cached
    /// implementation against an uncached one, declared state included").
    pub fn uncached(setup: &UnitSetup) -> Self {
        Self {
            cache: None,
            ..Self::new(setup)
        }
    }

    /// Its private state, as declared for replay.
    pub fn state(&self) -> &ScoutState {
        &self.state
    }
}

/// The destination and effective keep-away setting of an order (§3).
fn destination(view: &View) -> Option<(Vec2, bool)> {
    match view.order {
        Order::Scout(ScoutOrder::GoTo { point, keep_away }) => Some((*point, *keep_away)),
        // "Under `Recall`, `D` is the centre of the scout's own gate
        // rectangle and the effective keep-away setting is false."
        Order::Scout(ScoutOrder::Recall) => Some((view.arena.gate.centre(), false)),
        // The simulator never gives a scout a unit order (ref-11 §6 T5).
        Order::Unit(_) => None,
    }
}

/// A temporary block 9 m ahead along heading `h` (§8): "calculate the
/// block centre as `centre + Vec2::from_heading(h) × (r + C +
/// BLOCK_RADIUS)`".
fn block_ahead(centre: Vec2, h: f64, r: f64, t: u32) -> TempBlock {
    TempBlock {
        centre: centre + Vec2::from_heading(h) * (r + CLEARANCE + BLOCK_RADIUS),
        expires: t + BLOCK_TICKS,
    }
}

/// Whether the friendly right-of-way rule (§8) has the scout give way:
/// the nearest qualifying friend, the lowest roster position on a tie, has
/// a lower roster position than the scout's.
fn gives_way(view: &View) -> bool {
    let me = &view.me;
    let r = view.spec.radius;
    let mut best: Option<(f64, usize)> = None;
    for f in view.team {
        if f.roster_index == me.roster_index {
            continue;
        }
        let FriendStatus::Active { pos, .. } = f.status else {
            continue;
        };
        let Some(bearing) = heading_to(me.pos, pos) else {
            continue;
        };
        let rf = view.roster[f.roster_index].spec.radius;
        let d = me.pos.dist(pos);
        if d <= r + rf + 1.0 && signed_turn(me.heading, bearing).abs() <= FRAC_PI_2 {
            let k = f.roster_index;
            if best.is_none_or(|(bd, bk)| d < bd || (d == bd && k < bk)) {
                best = Some((d, k));
            }
        }
    }
    best.is_some_and(|(_, k)| k < me.roster_index)
}

impl ScoutController {
    /// One plan (§6) against the current blocks.
    fn plan(&mut self, view: &View, d: Vec2, keep_away: bool, escape: bool) -> Planned {
        let mut world = World::new(view, &self.state.blocks, keep_away);
        if !escape {
            world.add_friends_on(view, d);
        }
        let me = Me {
            centre: view.me.pos,
            heading: view.me.heading,
            speed: view.me.speed,
            radius: view.spec.radius,
            mover: Mover {
                top_speed: view.spec.top_speed,
                acceleration: view.spec.acceleration,
                turn_rate: view.spec.turn_rate,
            },
        };
        plan::plan(&me, &world, d, escape, self.cache.as_mut())
    }

    /// One call, in the order of work of §8.
    fn call(&mut self, view: &View) -> MoveCommand {
        let t = view.tick;
        let centre = view.me.pos;
        let r = view.spec.radius;
        let Some((d, keep_away)) = destination(view) else {
            self.inspection = Inspection::default();
            self.state.last_call = Some((t, false));
            return HOLD;
        };
        let previous = t.checked_sub(1);
        let st = &mut self.state;
        // 1. Discard expired blocks, read the order and threats, end an
        // expired yield; entering escape mode cancels a current yield.
        st.blocks.retain(|b| b.expires > t);
        if st.yield_end.is_some_and(|end| t >= end) {
            st.yield_end = None;
        }
        // "The scout is in escape mode exactly when keep-away is enabled
        // and its centre is hot."
        let escape = world::hot(&world::threats(view, keep_away), centre);
        if escape {
            st.yield_end = None;
        }
        // 2. An apparent obstruction: right of way in travelling mode,
        // otherwise exactly one contact block.
        let obstructed = previous.is_some()
            && st.last_call == previous.map(|p| (p, true))
            && view.me.speed == 0.0;
        let mut contact = false;
        if obstructed {
            let permitted = st.last_yield_start.is_none_or(|s| t - s >= BLOCK_TICKS);
            if !escape && permitted && gives_way(view) {
                st.yield_end = Some(t + YIELD_TICKS);
                st.last_yield_start = Some(t);
            } else {
                st.blocks.push(block_ahead(centre, view.me.heading, r, t));
                contact = true;
            }
        }
        // 3. Yield, or plan.
        let yielding = st.yield_end.is_some();
        let planned = (!yielding).then(|| self.plan(view, d, keep_away, escape));
        let mut command = planned.map_or(HOLD, |p| p.command);
        let mut final_plan = planned;
        // 4. The stall tracker.
        let st = &mut self.state;
        let tracked = match planned {
            Some(Planned {
                route: Route::Grid { target, cost },
                arrived: false,
                aim,
                ..
            }) if !escape => Some((target, cost, aim)),
            _ => None,
        };
        let mut stalled = None;
        match tracked {
            None => st.stall = None,
            Some((target, cost, aim)) => {
                let gap = st.last_call.map(|(p, _)| p) != previous || previous.is_none();
                let same = st.stall.filter(|s| {
                    !gap && s.destination.x.to_bits() == d.x.to_bits()
                        && s.destination.y.to_bits() == d.y.to_bits()
                        && s.keep_away == keep_away
                        && s.target == target
                });
                match same {
                    Some(mut s) if cost < s.low_cost => {
                        s.low_cost = cost;
                        s.low_tick = t;
                        st.stall = Some(s);
                    }
                    Some(s) if t - s.low_tick >= STALL_TICKS => {
                        st.stall = None;
                        stalled = Some(aim);
                    }
                    Some(_) => {}
                    // Cleared by a gap or a change, or never set: "the
                    // current call establishes the new low".
                    None => {
                        st.stall = Some(Stall {
                            destination: d,
                            keep_away,
                            target,
                            low_cost: cost,
                            low_tick: t,
                        })
                    }
                }
            }
        }
        if let Some(aim) = stalled {
            if !contact {
                let h = aim
                    .and_then(|a| heading_to(centre, a))
                    .unwrap_or(view.me.heading);
                st.blocks.push(block_ahead(centre, h, r, t));
                let again = self.plan(view, d, keep_away, escape);
                command = again.command;
                final_plan = Some(again);
            }
        }
        // 5. Remember the call.
        self.inspection = Inspection {
            escape,
            target: final_plan.and_then(|p| match p.route {
                Route::Grid { target, cost } => Some((target, cost)),
                _ => None,
            }),
            aim: final_plan.and_then(|p| p.aim),
        };
        self.state.last_call = Some((t, command.target_speed > 0.0));
        command
    }
}

impl Controller for ScoutController {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        // "It draws from no random stream" (§1.4): the simulator lends it
        // none, and it never asks.
        let _ = draws;
        self.call(view)
    }

    fn replay_state(&self) -> Vec<u64> {
        self.state.declare()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_scout_2() {
        assert_eq!(VERSION, "scout-2");
    }

    /// §9: absent state is explicit, every entry is declared, and a
    /// flag-only difference in the stall tracker is visible.
    #[test]
    fn the_declaration_covers_every_entry() {
        assert_eq!(ScoutState::default().declare(), vec![0, 0, 0, 0, 0]);
        let stall = Stall {
            destination: Vec2::new(1.5, -0.0),
            keep_away: true,
            target: Node { row: 4, column: 9 },
            low_cost: 140,
            low_tick: 77,
        };
        let full = ScoutState {
            last_call: Some((80, true)),
            blocks: vec![
                TempBlock {
                    centre: Vec2::new(10.0, 20.0),
                    expires: 130,
                },
                TempBlock {
                    centre: Vec2::new(11.0, 21.0),
                    expires: 135,
                },
            ],
            yield_end: Some(85),
            last_yield_start: Some(75),
            stall: Some(stall),
        };
        let w = full.declare();
        assert_eq!(
            w,
            vec![
                1,
                80,
                1,
                2,
                10.0f64.to_bits(),
                20.0f64.to_bits(),
                130,
                11.0f64.to_bits(),
                21.0f64.to_bits(),
                135,
                1,
                85,
                1,
                75,
                1,
                1.5f64.to_bits(),
                (-0.0f64).to_bits(),
                1,
                4,
                9,
                140,
                77
            ]
        );
        let mut off = full.clone();
        off.stall = Some(Stall {
            keep_away: false,
            ..stall
        });
        assert_ne!(off.declare(), w);
        // Block order is insertion order, and it is declared.
        let mut swapped = full.clone();
        swapped.blocks.swap(0, 1);
        assert_ne!(swapped.declare(), w);
    }
}
