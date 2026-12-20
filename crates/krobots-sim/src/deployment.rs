//! Deployment, launch pads and protection (ref-6 §2.1, ruleset v7 §2 and
//! §10.1 steps 1 and 4).
//!
//! A roster's unit `k` (counting from 0, in the deployment order the team
//! set) takes its gate's pad `k` and appears on tick `k × interval`. Until
//! then the pad is a closed launch pad: a disc that blocks movement, vision
//! and beams like an obstacle, but is not a static obstacle. The force field
//! drops and the unit appears together, in step 1 of its deployment tick.
//!
//! Protection is a flag on an active unit. It ends at the start of tick
//! `D + 60`, or in the movement step of the tick in which the unit's centre
//! leaves its gate rectangle, whichever comes first, and never comes back.

use crate::config::MatchParams;
use crate::field::Gate;
use crate::geom::{Circle, Vec2};
use crate::movement::{Body, Mobility};
use crate::unit::UnitSpec;

/// When and where one roster unit deploys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    /// The unit's place in its roster's deployment order, which is also the
    /// index of its pad in the gate's pad order.
    pub index: usize,
    /// The tick it appears on.
    pub tick: u32,
    /// The pad: centre and launch-pad radius.
    pub pad: Circle,
    /// The heading it appears with: the gate's inward heading.
    pub heading: f64,
}

/// A team's deployment schedule at one gate.
#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    /// One slot per roster unit, in deployment order.
    pub slots: Vec<Slot>,
}

/// Why a schedule could not be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    /// The roster has more units than the gate has pads.
    NotEnoughPads {
        /// Units in the roster.
        units: usize,
        /// Pads at the gate.
        pads: usize,
    },
}

impl Schedule {
    /// The schedule for `units` units at `gate`. Unit `k` takes pad `k` on
    /// tick `k × deployment_interval` (ref-6 §2, §2.1).
    pub fn new(gate: &Gate, params: &MatchParams, units: usize) -> Result<Self, ScheduleError> {
        if units > gate.pads.len() {
            return Err(ScheduleError::NotEnoughPads {
                units,
                pads: gate.pads.len(),
            });
        }
        let slots = (0..units)
            .map(|k| Slot {
                index: k,
                tick: params.deployment_tick(k as u32),
                pad: Circle {
                    centre: gate.pads[k],
                    radius: params.launch_pad_radius,
                },
                heading: gate.inward.heading(),
            })
            .collect();
        Ok(Self { slots })
    }

    /// The slots whose units appear on `tick` (step 1).
    pub fn deploying_on(&self, tick: u32) -> impl Iterator<Item = &Slot> + '_ {
        self.slots.iter().filter(move |s| s.tick == tick)
    }

    /// The launch pads still closed after step 1 of `tick`: those whose
    /// unit appears on a later tick. Pads the roster does not use are never
    /// in the list; they are bare ground from the start.
    pub fn closed_pads(&self, tick: u32) -> impl Iterator<Item = Circle> + '_ {
        self.slots
            .iter()
            .filter(move |s| s.tick > tick)
            .map(|s| s.pad)
    }

    /// The tick the last unit appears on, if there are any units.
    pub fn last_tick(&self) -> Option<u32> {
        self.slots.last().map(|s| s.tick)
    }
}

/// The body a unit appears as: on its pad, stationary, heading inward,
/// with full energy (ref-6 §2.1). Emitters are ready because nothing has
/// used them; cooldowns arrive with weapons in sprint 002.
pub fn spawn(spec: &UnitSpec, slot: &Slot) -> Body {
    Body {
        pos: slot.pad.centre,
        heading: slot.heading,
        speed: 0.0,
        energy: spec.energy_capacity,
        radius: spec.radius,
        mobility: Mobility::of(spec),
        velocity: Vec2::default(),
    }
}

/// The protection flag on an active unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Protection {
    /// The first tick on whose start protection has lapsed: `D + 60`.
    expires_at: u32,
    /// Whether the unit is still protected.
    on: bool,
}

impl Protection {
    /// Protection for a unit deployed on `tick`.
    pub fn new(tick: u32, params: &MatchParams) -> Self {
        Self {
            expires_at: tick + params.protection_ticks,
            on: true,
        }
    }

    /// Whether the unit is protected now.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The whole state, for replay hashing: the expiry tick and the flag.
    pub(crate) fn parts(&self) -> (u32, bool) {
        (self.expires_at, self.on)
    }

    /// Step 1 of `tick`: protection lapses at the start of tick `D + 60`.
    pub fn start_of_tick(&mut self, tick: u32) {
        if tick >= self.expires_at {
            self.on = false;
        }
    }

    /// Step 4, after movement: protection lapses when the unit's centre is
    /// outside its gate rectangle. The rectangle is closed (ref-6 §1: all
    /// boundaries inclusive), so a centre on the edge is still inside.
    pub fn after_movement(&mut self, centre: Vec2, gate: &Gate) {
        if !gate.area.contains(centre) {
            self.on = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Field;
    use crate::geom::point_segment_dist;
    use crate::movement::{resolve_movement, MoveCommand, Stop, Surroundings};
    use crate::reference;
    use crate::unit::Rules;

    #[test]
    fn unit_k_takes_pad_k_on_tick_2k_and_24_are_out_by_tick_46() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let gate = &field.gates[0];
        let s = Schedule::new(gate, &rules.params, 24).unwrap();
        for (k, slot) in s.slots.iter().enumerate() {
            assert_eq!(slot.index, k);
            assert_eq!(slot.tick, 2 * k as u32);
            assert_eq!(slot.pad.centre, gate.pads[k]);
            assert_eq!(slot.pad.radius, 12.0);
            assert_eq!(slot.heading, gate.inward.heading());
        }
        assert_eq!(s.last_tick(), Some(46));
        assert_eq!(s.deploying_on(46).count(), 1);
        assert_eq!(s.deploying_on(47).count(), 0);
        assert_eq!(s.deploying_on(3).count(), 0);
        assert_eq!(s.closed_pads(46).count(), 0);
    }

    #[test]
    fn pads_close_until_their_unit_appears_and_unused_pads_are_bare() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let gate = &field.gates[0];
        let s = Schedule::new(gate, &rules.params, 5).unwrap();
        // Before any tick: all five closed. Step 1 of tick 0 opens pad 0.
        let closed: Vec<Vec2> = s.closed_pads(0).map(|c| c.centre).collect();
        assert_eq!(closed, gate.pads[1..5].to_vec());
        let closed: Vec<Vec2> = s.closed_pads(7).map(|c| c.centre).collect();
        assert_eq!(closed, gate.pads[4..5].to_vec());
        assert_eq!(s.closed_pads(8).count(), 0);
        // Pads 5 to 23 are never closed.
        for t in 0..10 {
            assert!(s.closed_pads(t).all(|c| gate.pads[..5].contains(&c.centre)));
        }
    }

    #[test]
    fn a_roster_larger_than_the_gate_is_refused() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        assert_eq!(
            Schedule::new(&field.gates[0], &rules.params, 25),
            Err(ScheduleError::NotEnoughPads {
                units: 25,
                pads: 24
            })
        );
    }

    #[test]
    fn a_unit_appears_stationary_heading_inward_with_full_energy() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let heavy = rules.build(&reference::heavy()).unwrap();
        for gate in &field.gates {
            let s = Schedule::new(gate, &rules.params, 1).unwrap();
            let b = spawn(&heavy, &s.slots[0]);
            assert_eq!(b.pos, gate.pads[0]);
            assert_eq!(b.heading, gate.inward.heading());
            assert_eq!((b.speed, b.velocity), (0.0, Vec2::default()));
            assert_eq!(b.energy, heavy.energy_capacity);
            assert_eq!(b.radius, heavy.radius);
        }
    }

    /// ref-6 §2.1: "from every pad the straight path along the inward
    /// heading clears every pad still closed by at least 6 m, even for an L
    /// chassis". Checked geometrically for every pad of every Crossroads
    /// gate, out to the far side of the field.
    #[test]
    fn every_inward_path_clears_every_still_closed_pad_by_6_m() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let l_radius = 12.0;
        for gate in &field.gates {
            let s = Schedule::new(gate, &rules.params, 24).unwrap();
            for (k, slot) in s.slots.iter().enumerate() {
                let from = slot.pad.centre;
                let to = from + gate.inward.vector() * field.diagonal();
                for later in &s.slots[k + 1..] {
                    let gap = point_segment_dist(later.pad.centre, from, to)
                        - later.pad.radius
                        - l_radius;
                    assert!(gap >= 6.0 - 1e-9, "gate {} pad {k}: gap {gap}", gate.number);
                }
            }
        }
    }

    /// The same property played out: 24 Heavies (L chassis) at every gate
    /// deploy on schedule and drive straight inward at full speed. All 72
    /// (three Crossroads gates) are on the field after step 1 of tick 46,
    /// no unit is ever stopped by a closed pad, and every one has made
    /// real progress inward by tick 60.
    #[test]
    fn twenty_four_heavies_per_gate_deploy_and_drive_out_unhindered() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let heavy = rules.build(&reference::heavy()).unwrap();
        let schedules: Vec<Schedule> = field
            .gates
            .iter()
            .map(|g| Schedule::new(g, &rules.params, 24).unwrap())
            .collect();
        // (body, gate index, pad centre, deployment tick)
        let mut bodies: Vec<Body> = Vec::new();
        let mut origin: Vec<(usize, Vec2, u32)> = Vec::new();
        for tick in 0..=60 {
            for (g, s) in schedules.iter().enumerate() {
                for slot in s.deploying_on(tick) {
                    bodies.push(spawn(&heavy, slot));
                    origin.push((g, slot.pad.centre, slot.tick));
                }
            }
            let expected = 3 * (tick.min(46) as usize / 2 + 1);
            assert_eq!(bodies.len(), expected, "tick {tick}");
            let closed: Vec<Circle> = schedules.iter().flat_map(|s| s.closed_pads(tick)).collect();
            assert_eq!(closed.len(), 72 - expected, "tick {tick}");
            let env = Surroundings::of(&field, closed);
            let cmds = vec![
                Some(MoveCommand {
                    target_speed: heavy.top_speed,
                    turn: 0.0,
                });
                bodies.len()
            ];
            let out = resolve_movement(&env, &mut bodies, &cmds);
            for (i, o) in out.iter().enumerate() {
                assert!(
                    !o.stopped_by.iter().any(|s| matches!(s, Stop::Pad(_))),
                    "tick {tick}: unit {i} stopped by a closed pad"
                );
            }
        }
        assert_eq!(bodies.len(), 72);
        for (b, &(g, pad, d)) in bodies.iter().zip(&origin) {
            let inward = field.gates[g].inward.vector();
            let progress = (b.pos - pad).dot(inward);
            // Ticks 0..=60 less the deployment tick, accelerating at vmax/15:
            // even the last (tick 46, 15 ticks) covers well over 10 m.
            assert!(progress > 10.0, "unit from tick {d}: {progress}");
        }
    }

    /// The other side of it: closed pads really are in the way. On
    /// Crossroads no deployed unit can reach a pad behind it before it opens
    /// (the column behind opens 8 ticks later), so a Trooper is placed just
    /// outside gate 1, 1 m below the last pad (23, tick 46), and drives up
    /// into it on tick 10. It is stopped touching the pad.
    #[test]
    fn a_closed_pad_stops_a_unit_driving_into_it() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let gate = &field.gates[0];
        let s = Schedule::new(gate, &rules.params, 24).unwrap();
        let last = s.slots[23];
        assert_eq!((last.tick, last.pad.centre), (46, Vec2::new(45.0, 495.0)));
        let trooper = rules.build_trooper();
        let mut b = spawn(&trooper, &last);
        b.pos = Vec2::new(45.0, 495.0 + 12.0 + trooper.radius + 1.0);
        b.heading = std::f64::consts::FRAC_PI_2; // up the screen
        b.speed = trooper.top_speed;
        let mut bodies = vec![b];
        let closed: Vec<Circle> = s.closed_pads(10).collect();
        let k = closed
            .iter()
            .position(|c| c.centre == last.pad.centre)
            .unwrap();
        let env = Surroundings::of(&field, closed);
        let cmd = Some(MoveCommand {
            target_speed: trooper.top_speed,
            turn: 0.0,
        });
        let out = resolve_movement(&env, &mut bodies, &[cmd]);
        assert_eq!(out[0].stopped_by, vec![Stop::Pad(k)]);
        assert!((out[0].distance - 1.0).abs() < 1e-9);
        assert!((bodies[0].pos.dist(last.pad.centre) - (12.0 + trooper.radius)).abs() < 1e-9);
        // Once the pad has opened (after tick 46) the way is clear.
        let env = Surroundings::of(&field, s.closed_pads(46).collect());
        let mut bodies = vec![spawn(&trooper, &last)];
        bodies[0].pos = Vec2::new(45.0, 495.0 + 12.0 + trooper.radius + 1.0);
        bodies[0].heading = std::f64::consts::FRAC_PI_2;
        bodies[0].speed = trooper.top_speed;
        let out = resolve_movement(&env, &mut bodies, &[cmd]);
        assert!(!out[0].stopped());
    }
    #[test]
    fn protection_ends_at_the_start_of_tick_d_plus_60() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let gate = &field.gates[0];
        let mut p = Protection::new(10, &rules.params);
        for tick in 10..70 {
            p.start_of_tick(tick);
            p.after_movement(gate.pads[0], gate);
            assert!(p.is_on(), "tick {tick}");
        }
        p.start_of_tick(70);
        assert!(!p.is_on());
    }

    #[test]
    fn protection_ends_in_the_movement_step_that_leaves_the_gate_and_never_returns() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let gate = &field.gates[0];
        let mut p = Protection::new(0, &rules.params);
        // On the gate's edge is still inside: boundaries are inclusive.
        let edge = Vec2::new(gate.area.max.x, gate.area.centre().y);
        p.after_movement(edge, gate);
        assert!(p.is_on());
        let out = edge + Vec2::new(1e-9, 0.0);
        p.after_movement(out, gate);
        assert!(!p.is_on());
        // Driving back in, or the clock still running, changes nothing.
        p.after_movement(gate.area.centre(), gate);
        p.start_of_tick(5);
        assert!(!p.is_on());
    }

    /// Played out: a Trooper deployed on pad 0 of gate 1 at tick 0 drives
    /// inward. Protection is lost in the movement step of the first tick
    /// that ends with its centre outside the gate rectangle (tick 15), and
    /// not a tick later.
    #[test]
    fn a_unit_driving_out_loses_protection_on_the_tick_it_leaves() {
        let rules = Rules::ref9();
        let field = Field::crossroads();
        let gate = &field.gates[0];
        let trooper = rules.build_trooper();
        let s = Schedule::new(gate, &rules.params, 1).unwrap();
        let mut bodies = vec![spawn(&trooper, &s.slots[0])];
        let mut p = Protection::new(0, &rules.params);
        let env = Surroundings::of(&field, vec![]);
        for tick in 0..60 {
            p.start_of_tick(tick);
            assert!(p.is_on(), "tick {tick}: lost before leaving");
            resolve_movement(
                &env,
                &mut bodies,
                &[Some(MoveCommand {
                    target_speed: trooper.top_speed,
                    turn: 0.0,
                })],
            );
            p.after_movement(bodies[0].pos, gate);
            if !gate.area.contains(bodies[0].pos) {
                assert!(!p.is_on());
                assert_eq!(tick, 15);
                return;
            }
            assert!(p.is_on());
        }
        panic!("never left the gate");
    }
}
