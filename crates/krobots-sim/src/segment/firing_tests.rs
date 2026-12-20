//! Firing requests after checkpoint 2 (korg:5560): request results and
//! ready ticks (Q3), independent emitters and energy priority (B3), the
//! combat hash with a real hit (B4), and post-movement firing and mutual
//! stuns (B5). Each test quotes the rule it checks.

use super::combat_tests::{aim, beam, draw, index, run_to, unit};
use super::tests::{duel, duel_rules, hit};
use super::*;
use crate::catalogue::BeamAccuracy;
use crate::unit::UnitChoice;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

/// What a controller saw on one call.
#[derive(Clone, Debug)]
pub(super) struct Seen {
    pub k: usize,
    pub tick: u32,
    pub results: Vec<FireResult>,
    pub team: Vec<FriendStatus>,
}

pub(super) type Log = Rc<RefCell<Vec<Seen>>>;
pub(super) type FirePlan = Rc<dyn Fn(usize, &View) -> Vec<FireRequest>>;
pub(super) type SpeedPlan = Rc<dyn Fn(usize, &View) -> f64>;

/// Logs every call and fires and drives by its plans.
struct Recorder {
    k: usize,
    log: Log,
    fire: FirePlan,
    speed: SpeedPlan,
    /// Draws made and discarded on every call.
    extra: u64,
}
impl Controller for Recorder {
    fn command(&mut self, view: &View, draws: &mut dyn Draws) -> MoveCommand {
        for _ in 0..self.extra {
            draws.next_u64();
        }
        self.log.borrow_mut().push(Seen {
            k: self.k,
            tick: view.tick,
            results: view.results.to_vec(),
            team: view.team.iter().map(|r| r.status.clone()).collect(),
        });
        MoveCommand {
            target_speed: (self.speed)(self.k, view),
            turn: 0.0,
        }
    }
    fn fire(&mut self, view: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        (self.fire)(self.k, view)
    }
}
struct Recorders(Log, FirePlan, SpeedPlan, Rc<dyn Fn(usize) -> u64>);
impl TeamProgram for Recorders {
    fn name(&self) -> &str {
        "recorders"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        let k = setup.roster_index;
        Box::new(Recorder {
            k,
            log: self.0.clone(),
            fire: self.1.clone(),
            speed: self.2.clone(),
            extra: (self.3)(k),
        })
    }
}

/// A team of `n` units of one design that log what they see and fire and
/// drive by the given plans.
pub(super) fn recorders(
    gate: u32,
    design: UnitChoice,
    n: usize,
    fire: impl Fn(usize, &View) -> Vec<FireRequest> + 'static,
    speed: impl Fn(usize, &View) -> f64 + 'static,
) -> (TeamEntry, Log) {
    recorders_drawing(gate, design, n, fire, speed, |_| 0)
}

/// As [`recorders`], each unit also making and discarding `extra(k)`
/// random draws on every call.
pub(super) fn recorders_drawing(
    gate: u32,
    design: UnitChoice,
    n: usize,
    fire: impl Fn(usize, &View) -> Vec<FireRequest> + 'static,
    speed: impl Fn(usize, &View) -> f64 + 'static,
    extra: impl Fn(usize) -> u64 + 'static,
) -> (TeamEntry, Log) {
    let log = Log::default();
    let entry = TeamEntry {
        entrant: 100 + u64::from(gate),
        gate,
        roster: Roster::from_groups(format!("gate {gate}"), vec![(n, design)]),
        program: Box::new(Recorders(
            log.clone(),
            Rc::new(fire),
            Rc::new(speed),
            Rc::new(extra),
        )),
    };
    (entry, log)
}

/// A team of `n` units of one design that stand still and never fire.
pub(super) fn idle(gate: u32, design: UnitChoice, n: usize) -> TeamEntry {
    recorders(gate, design, n, |_, _| Vec::new(), |_, _| 0.0).0
}

fn still(_: usize, _: &View) -> f64 {
    0.0
}

/// What unit `k` saw on `tick`.
pub(super) fn seen(log: &Log, k: usize, tick: u32) -> Seen {
    log.borrow()
        .iter()
        .find(|s| s.k == k && s.tick == tick)
        .cloned()
        .unwrap_or_else(|| panic!("unit {k} not called on tick {tick}"))
}

pub(super) fn lob(x: f64, y: f64) -> FireRequest {
    FireRequest {
        emitter: 0,
        aim: Aim::Point(Vec2::new(x, y)),
        target: None,
    }
}

fn fired(n: usize) -> Vec<FireResult> {
    vec![FireResult::Fired; n]
}

fn refused(r: Refusal) -> FireResult {
    FireResult::Refused(r)
}

/// Sets a unit's energy so that after step 1's recharge it holds `e`.
pub(super) fn energy_after_recharge(s: &mut Segment, gate: u32, k: usize, e: f64) {
    let i = index(s, gate, k);
    let rate = spec_of_unit(&s.teams, &s.units[i]).recharge;
    s.units[i].body.energy = e - rate;
}

// ---------------------------------------------------------------- Q3 ----

/// ref-8 §4.9 [council]: "An emitter's ready tick is initially its unit's
/// deployment tick. An accepted shot on tick `t` sets that emitter's ready
/// tick to `t + C`. [...] A refusal leaves the ready tick unchanged."
/// Ruleset §6.2 v9 [council]: "An active unit, including a protected one,
/// also reports the ready tick of each of its emitters, in emitter order.
/// Its own controller, its teammates and its coach receive this
/// information at the observation step. The reports of waiting, stunned and
/// disabled units are unchanged." Unit 1 deploys on tick 5 under
/// protection; unit 0 fires its B2 on tick 6.
#[test]
fn ready_ticks_start_at_deployment_and_are_in_the_friendly_report() {
    let mut rules = Rules::ref9();
    rules.params.deployment_interval = 5;
    let (one, log) = recorders(
        1,
        UnitChoice::Trooper,
        2,
        |k, v| {
            if k == 0 && v.tick == 6 {
                vec![beam(0, PI)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s =
        Segment::new_unvalidated(rules, duel(), vec![one, idle(2, UnitChoice::Trooper, 1)], 3)
            .unwrap();
    let i = index_after(&mut s, 0, 1, 0);
    assert_eq!(s.units[i].ready_on, vec![0]);
    run_to(&mut s, 5);
    assert_eq!(s.units[index(&s, 1, 1)].ready_on, vec![5]);
    // Unit 0 sees its teammate, protected, with its ready tick, and the
    // teammate sees itself the same way; waiting units report no ready
    // tick.
    for k in [0, 1] {
        match &seen(&log, k, 5).team[1] {
            FriendStatus::Active {
                protected, ready, ..
            } => assert_eq!((*protected, ready.clone()), (true, vec![5])),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(
        seen(&log, 0, 4).team[1],
        FriendStatus::Waiting { deploys_on: 5 }
    );
    // Unit 0 is still under protection on tick 6, so its shot is refused
    // and its ready tick stays at its deployment tick.
    run_to(&mut s, 7);
    let r0 = seen(&log, 0, 7);
    assert_eq!(r0.results, vec![refused(Refusal::Protected)]);
    match &r0.team[0] {
        FriendStatus::Active { ready, .. } => assert_eq!(ready, &vec![0]),
        other => panic!("{other:?}"),
    }
}

/// Runs to `tick` and returns where gate `gate`'s unit `k` is stored.
fn index_after(s: &mut Segment, tick: u32, gate: u32, k: usize) -> usize {
    run_to(s, tick);
    index(s, gate, k)
}

/// An accepted shot sets the ready tick to `t + C`, reported next tick; a
/// shot is legal on the deployment tick itself ("ready whenever the current
/// tick is at least its ready tick").
#[test]
fn an_accepted_shot_moves_the_ready_tick_and_the_report_shows_it() {
    let (one, log) = recorders(
        1,
        UnitChoice::Trooper,
        1,
        |_, v| {
            if v.tick == 0 || v.tick == 12 {
                vec![beam(0, PI)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    run_to(&mut s, 13);
    assert_eq!(seen(&log, 0, 1).results, fired(1));
    match &seen(&log, 0, 1).team[0] {
        FriendStatus::Active { ready, .. } => assert_eq!(ready, &vec![30]),
        other => panic!("{other:?}"),
    }
    assert_eq!(seen(&log, 0, 13).results, vec![refused(Refusal::NotReady)]);
    assert_eq!(s.units[index(&s, 1, 0)].ready_on, vec![30]);
}

/// Ruleset §6.2 v9 [council]: "A unit's controller alone receives the
/// result of each firing request it issued, in request order. [...]
/// Results become available at the next observation step and are supplied
/// once, on the controller's next call." ref-8 §4.9 [council]: the reasons
/// in order, "The first four reasons each record one controller fault.
/// Naming an existing emitter reserves its request for that tick before the
/// remaining checks, even when the request is refused."
#[test]
fn request_results_are_private_ordered_and_supplied_once() {
    let (one, log) = recorders(
        1,
        crate::reference::beam_battery(),
        2,
        |k, v| {
            if k == 0 && v.tick == 1 {
                vec![
                    beam(7, 0.0),
                    FireRequest {
                        emitter: 0,
                        aim: Aim::Point(Vec2::new(1.0, 1.0)),
                        target: None,
                    },
                    beam(1, f64::NAN),
                    beam(1, PI),
                    beam(2, PI),
                    beam(2, PI),
                    beam(0, PI),
                ]
            } else if k == 0 && v.tick == 2 {
                vec![beam(2, PI)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    run_to(&mut s, 3);
    assert!(seen(&log, 0, 1).results.is_empty());
    assert_eq!(
        seen(&log, 0, 2).results,
        vec![
            refused(Refusal::NoSuchEmitter),
            refused(Refusal::WrongAimKind),
            refused(Refusal::NonFiniteAim),
            refused(Refusal::Duplicate),
            FireResult::Fired,
            refused(Refusal::Duplicate),
            // Emitter 0 was reserved by the wrong-kind request.
            refused(Refusal::Duplicate),
        ]
    );
    assert_eq!(unit(&s, 1, 0).command_faults, 6);
    // Supplied once: tick 3 shows only tick 2's single request.
    assert_eq!(seen(&log, 0, 3).results, vec![refused(Refusal::NotReady)]);
    // The teammate never sees them.
    for t in 0..=3 {
        assert!(seen(&log, 1, t).results.is_empty());
    }
}

/// The ruled precedence where several reasons apply, one pair at a time:
/// protected before not ready, not ready before the lob aim tests, the
/// field before the distance, the distance before energy.
#[test]
fn refusal_reasons_take_the_ruled_precedence() {
    // A light mortar (L1: 120 to 400 m, cooldown 80, energy 40) at gate 1.
    let field = || Field {
        name: "wide".into(),
        width: 1000.0,
        height: 600.0,
        ..duel()
    };
    let shots = |reqs: fn(u32) -> Vec<FireRequest>, rules: Rules, low: bool| {
        let (one, log) = recorders(
            1,
            crate::reference::light_mortar(),
            1,
            move |_, v| reqs(v.tick),
            still,
        );
        let mut s = Segment::new_unvalidated(
            rules,
            field(),
            vec![one, idle(2, UnitChoice::Trooper, 1)],
            3,
        )
        .unwrap();
        run_to(&mut s, 0);
        if low {
            energy_after_recharge(&mut s, 1, 0, 10.0);
        }
        run_to(&mut s, 2);
        (seen(&log, 0, 2).results, s)
    };
    // Unit at its pad (115, 95). Off the field and out of range, not ready,
    // protected: protected wins.
    let (r, _) = shots(
        |t| {
            if t == 1 {
                vec![lob(-1.0, 95.0)]
            } else {
                Vec::new()
            }
        },
        Rules::ref9(),
        true,
    );
    assert_eq!(r, vec![refused(Refusal::Protected)]);
    // Without protection: fired on 0 (cooldown 80), so on 1 not ready wins
    // over an aim off the field.
    let (r, _) = shots(
        |t| match t {
            0 => vec![lob(415.0, 95.0)],
            1 => vec![lob(-1.0, 95.0)],
            _ => Vec::new(),
        },
        duel_rules(),
        false,
    );
    assert_eq!(r, vec![refused(Refusal::NotReady)]);
    // Off the field (and out of range, and unaffordable): the field.
    let (r, _) = shots(
        |t| {
            if t == 1 {
                vec![lob(-1.0, 95.0)]
            } else {
                Vec::new()
            }
        },
        duel_rules(),
        true,
    );
    assert_eq!(r, vec![refused(Refusal::AimOffField)]);
    // On the field but too near, and unaffordable: the distance.
    let (r, _) = shots(
        |t| {
            if t == 1 {
                vec![lob(200.0, 95.0)]
            } else {
                Vec::new()
            }
        },
        duel_rules(),
        true,
    );
    assert_eq!(r, vec![refused(Refusal::AimOutOfRange)]);
    // In range and unaffordable: energy.
    let (r, _) = shots(
        |t| {
            if t == 1 {
                vec![lob(415.0, 95.0)]
            } else {
                Vec::new()
            }
        },
        duel_rules(),
        true,
    );
    assert_eq!(r, vec![refused(Refusal::NoEnergy)]);
}

/// "A stun does not discard pending results." The unit fires on tick 1 and
/// is stunned in step 6 of the same tick; its controller next runs on its
/// reboot tick and is given tick 1's result then, once.
#[test]
fn a_stun_keeps_pending_results_until_the_reboot() {
    let (one, log) = recorders(
        1,
        UnitChoice::Trooper,
        1,
        |_, v| {
            if v.tick == 1 {
                vec![beam(0, PI), beam(3, PI)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    s.script_hits([hit(1, 1, 0, 6)]);
    run_to(&mut s, 1);
    let i = index(&s, 1, 0);
    let back = s.units[i]
        .vitals
        .returns_on(spec_of_unit(&s.teams, &s.units[i]))
        .unwrap();
    assert_eq!(
        s.units[i].pending,
        vec![FireResult::Fired, refused(Refusal::NoSuchEmitter)]
    );
    run_to(&mut s, back + 1);
    assert!(log.borrow().iter().all(|c| c.tick <= 1 || c.tick >= back));
    assert_eq!(
        seen(&log, 0, back).results,
        vec![FireResult::Fired, refused(Refusal::NoSuchEmitter)]
    );
    assert!(seen(&log, 0, back + 1).results.is_empty());
}

// ---------------------------------------------------------------- B3 ----

/// B3 (korg:5560), Astra's table, with the reference Beam battery (five
/// B1: power 1, 150 m, cooldown 20, energy 8). ref-8 §4.9: "Requests are
/// taken in the controller's order. Each is checked against the energy
/// left after movement and after the requests before it." "Each emitter
/// has its own aim and its own cooldown."
#[test]
fn emitters_fire_independently_in_request_order() {
    let rows: [(f64, &[usize], &[usize], u64); 4] = [
        (16.0, &[4, 1, 3], &[4, 1], 0),
        (16.0, &[3, 1, 4], &[3, 1], 0),
        (40.0, &[4, 3, 2, 1, 0], &[0, 1, 2, 3, 4], 0),
        (8.0, &[4, 4, 1], &[4], 1),
    ];
    for (energy, order, want, faults) in rows {
        let plan: Vec<usize> = order.to_vec();
        let (one, log) = recorders(
            1,
            crate::reference::beam_battery(),
            1,
            move |_, v| {
                if v.tick == 1 {
                    plan.iter().map(|&e| beam(e, PI)).collect()
                } else if v.tick == 2 {
                    // Every emitter again: only those that did not fire on
                    // tick 1 are ready.
                    (0..5).map(|e| beam(e, PI)).collect()
                } else {
                    Vec::new()
                }
            },
            still,
        );
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![one, idle(2, UnitChoice::Trooper, 1)],
            3,
        )
        .unwrap();
        run_to(&mut s, 0);
        energy_after_recharge(&mut s, 1, 0, energy);
        run_to(&mut s, 1);
        let u = unit(&s, 1, 0);
        assert_eq!(u.energy, 0.0, "{order:?}");
        assert_eq!(u.command_faults, faults, "{order:?}");
        // "the canonical shot log is sorted by emitter. Ascending log
        // order is correct even when affordability was decided in another
        // order" (Astra, checkpoint 2).
        let logged: Vec<usize> = s.shots().iter().map(|x| x.emitter).collect();
        let mut sorted = want.to_vec();
        sorted.sort();
        assert_eq!(logged, sorted, "{order:?}: the log is in emitter order");
        let ready = &s.units[index(&s, 1, 0)].ready_on;
        for (e, &r) in ready.iter().enumerate() {
            let expect = if want.contains(&e) { 21 } else { 0 };
            assert_eq!(r, expect, "{order:?} emitter {e}");
        }
        // Tick 2, with energy for all: exactly the emitters still ready
        // fire, while the others cool down.
        energy_after_recharge(&mut s, 1, 0, 40.0);
        run_to(&mut s, 3);
        let results = seen(&log, 0, 3).results;
        assert_eq!(results.len(), 5);
        for (e, &r) in results.iter().enumerate() {
            let expect = if want.contains(&e) {
                refused(Refusal::NotReady)
            } else {
                FireResult::Fired
            };
            assert_eq!(r, expect, "{order:?} emitter {e}");
        }
    }
}

/// B3: two accepted emitters on one unit, fired at the same enemy in both
/// request orders, each roll the same draw, which belongs to the emitter
/// (ref-8 §4.9 [council]: "The order of firing requests [...] do[es] not
/// affect those draws").
#[test]
fn exchanging_two_emitters_requests_leaves_each_emitters_draw() {
    let outcomes = |first: usize, second: usize| {
        let order = [first, second];
        let (one, _) = recorders(
            1,
            crate::reference::beam_battery(),
            1,
            move |_, v| {
                if v.tick == 1 {
                    order.iter().map(|&e| beam(e, 0.0)).collect()
                } else {
                    Vec::new()
                }
            },
            still,
        );
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![one, idle(2, UnitChoice::Trooper, 1)],
            11,
        )
        .unwrap();
        run_to(&mut s, 1);
        let by: Vec<(usize, f64)> = s
            .shots()
            .iter()
            .map(|x| match x.outcome {
                BeamOutcome::Hit { draw, .. } | BeamOutcome::Miss { draw, .. } => (x.emitter, draw),
                other => panic!("{other:?}"),
            })
            .collect();
        (by, draw(&s, 1, 1, 0, 1), draw(&s, 1, 1, 0, 3))
    };
    let (a, d1, d3) = outcomes(1, 3);
    let (b, _, _) = outcomes(3, 1);
    assert_eq!(a, b);
    assert_eq!(a, vec![(1, d1), (3, d3)]);
    assert_ne!(d1, d3);
}

// ---------------------------------------------------------------- B4 ----

/// B4 (korg:5560): a segment with a genuine hit, and every piece of combat
/// state changed and restored one at a time. Each change alters the hash
/// and each restoration recovers it.
#[test]
fn every_piece_of_combat_state_is_in_the_hash() {
    fn east_on_1(k: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 1 && k == 0 {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    let mut s = (0..60u64)
        .map(|seed| {
            let (one, _) = recorders(1, UnitChoice::Trooper, 1, east_on_1, still);
            let mut s = Segment::new_unvalidated(
                duel_rules(),
                duel(),
                vec![one, idle(2, UnitChoice::Trooper, 1)],
                seed,
            )
            .unwrap();
            run_to(&mut s, 1);
            s
        })
        .find(|s| !s.hits().is_empty())
        .expect("a seed with a hit");
    // A lob in flight and a pending result too.
    s.in_flight.push(LobShot {
        launch_distance: 300.0,
        tick: 1,
        lands_on: 41,
        gate: 1,
        roster_index: 0,
        emitter: 0,
        from: Vec2::new(1.0, 2.0),
        aim: Vec2::new(3.0, 4.0),
        impact: Vec2::new(5.0, 6.0),
        power: 2,
        blast_radius: 20.0,
    });
    s.lobs.push(s.in_flight[0]);
    let i = index(&s, 1, 0);
    let h0 = s.state_hash();
    let check = |s: &mut Segment,
                 what: &str,
                 change: &dyn Fn(&mut Segment),
                 undo: &dyn Fn(&mut Segment)| {
        change(s);
        assert_ne!(s.state_hash(), h0, "{what}");
        undo(s);
        assert_eq!(s.state_hash(), h0, "{what} restored");
    };
    check(
        &mut s,
        "ready tick",
        &|s| s.units[i].ready_on[0] += 1,
        &|s| s.units[i].ready_on[0] -= 1,
    );
    check(
        &mut s,
        "fault count",
        &|s| s.units[i].command_faults += 1,
        &|s| s.units[i].command_faults -= 1,
    );
    assert_eq!(s.units[i].pending, vec![FireResult::Fired]);
    check(
        &mut s,
        "pending result",
        &|s| s.units[i].pending[0] = FireResult::Refused(Refusal::NoEnergy),
        &|s| s.units[i].pending[0] = FireResult::Fired,
    );
    let shot = s.shots[0];
    check(
        &mut s,
        "shot draw",
        &|s| {
            if let BeamOutcome::Hit { draw, .. } = &mut s.shots[0].outcome {
                *draw += 1e-9;
            }
        },
        &|s| s.shots[0] = shot,
    );
    check(
        &mut s,
        "shot outcome",
        &|s| {
            if let BeamOutcome::Hit {
                gate,
                roster_index,
                distance,
                chance,
                draw,
            } = s.shots[0].outcome
            {
                s.shots[0].outcome = BeamOutcome::Miss {
                    gate,
                    roster_index,
                    distance,
                    chance,
                    draw,
                };
            }
        },
        &|s| s.shots[0] = shot,
    );
    let rec = s.hits[0];
    check(
        &mut s,
        "hit validity",
        &|s| s.hits[0].valid = !s.hits[0].valid,
        &|s| s.hits[0] = rec,
    );
    check(
        &mut s,
        "launch position",
        &|s| s.hits[0].launch_pos.x += 1.0,
        &|s| s.hits[0] = rec,
    );
    check(
        &mut s,
        "starting life",
        &|s| s.hits[0].target_life = Life::Stunned { since: 0 },
        &|s| s.hits[0] = rec,
    );
    let lob = s.in_flight[0];
    check(
        &mut s,
        "lob in flight",
        &|s| s.in_flight[0].impact.x += 1.0,
        &|s| s.in_flight[0] = lob,
    );
    check(
        &mut s,
        "launch distance",
        &|s| s.in_flight[0].launch_distance += 1e-9,
        &|s| s.in_flight[0] = lob,
    );
    check(&mut s, "lob log", &|s| s.lobs[0].lands_on += 1, &|s| {
        s.lobs[0] = lob
    });
}

// ---------------------------------------------------------------- B5 ----

/// B5.1 (korg:5560): ruleset §5.1, accuracy "falls with the target's speed
/// across the beam"; ref-8 §4.5 uses the target's velocity after this
/// tick's movement, and the shooter's own motion does not enter it. Gate
/// 2's unit drives west while gate 1's unit fires a diagonal beam at it;
/// then the shooter drives and the target stands. Distance and chance are
/// recomputed from the post-movement positions and velocity.
#[test]
fn the_crossing_speed_is_the_targets_after_movement_and_excludes_the_shooters() {
    for moving_gate in [2u32, 1] {
        let fire_at = |_: usize, v: &View| -> Vec<FireRequest> {
            if v.tick == 4 {
                let target = Vec2::new(150.0, 95.0);
                vec![beam(0, aim(v.me.pos, target))]
            } else {
                Vec::new()
            }
        };
        let drive = move |_: usize, _: &View| 1.0;
        let (one, _) = if moving_gate == 1 {
            recorders(1, UnitChoice::Trooper, 2, fire_at, drive)
        } else {
            recorders(1, UnitChoice::Trooper, 2, fire_at, still)
        };
        let (two, _) = if moving_gate == 2 {
            recorders(2, UnitChoice::Trooper, 1, |_, _| Vec::new(), drive)
        } else {
            recorders(2, UnitChoice::Trooper, 1, |_, _| Vec::new(), still)
        };
        let mut s = Segment::new_unvalidated(duel_rules(), duel(), vec![one, two], 5).unwrap();
        run_to(&mut s, 4);
        let shot = s
            .shots()
            .iter()
            .find(|x| x.roster_index == 1)
            .copied()
            .expect("unit 1 fired");
        let target = unit(&s, 2, 0);
        let shooter = unit(&s, 1, 1);
        assert_eq!(shot.from, shooter.pos);
        let dir = Vec2::from_heading(shot.heading);
        let d = crate::beam::ray_circle(
            shot.from,
            dir,
            &Circle {
                centre: target.pos,
                radius: 8.0,
            },
        )
        .unwrap();
        let vt = crate::beam::crossing_speed(target.velocity, dir);
        if moving_gate == 2 {
            assert!(vt > 0.1, "{vt}");
            assert!(shooter.speed == 0.0);
        } else {
            assert!(shooter.speed > 0.1);
            assert_eq!(vt, 0.0);
        }
        let p = BeamAccuracy::ref9().chance(8.0, d, 220.0, vt);
        match shot.outcome {
            BeamOutcome::Hit {
                distance, chance, ..
            }
            | BeamOutcome::Miss {
                distance, chance, ..
            } => {
                assert_eq!(distance, d);
                assert_eq!(chance, p);
            }
            other => panic!("{other:?}"),
        }
    }
}

/// B5.2: ruleset §2, "A deployed unit is protected until it leaves the gate
/// area [...] A protected unit cannot [...] fire"; the tick (§10.1) lapses
/// protection in step 4 and takes firing requests in step 5. A unit driving
/// out of its gate fires on the tick its centre leaves; one that stops
/// inside stays refused. Also: energy is checked after movement, so a shot
/// affordable before this tick's movement and not after it is refused.
#[test]
fn firing_follows_this_ticks_movement() {
    let mut rules = Rules::ref9();
    rules.params.deployment_interval = 0;
    let (one, log) = recorders(
        1,
        UnitChoice::Trooper,
        2,
        |_, _| vec![beam(0, PI / 2.0)],
        // Unit 0 drives out east; unit 1 creeps and stops well inside.
        |k, v| {
            if k == 0 || v.me.pos.x < 118.0 {
                1.0
            } else {
                0.0
            }
        },
    );
    let mut s =
        Segment::new_unvalidated(rules, duel(), vec![one, idle(2, UnitChoice::Trooper, 1)], 5)
            .unwrap();
    let mut left = None;
    while left.is_none() {
        s.step();
        let u = unit(&s, 1, 0);
        if !u.protected {
            left = Some(s.tick() - 1);
            assert!(u.pos.x > 130.0);
        }
    }
    let left = left.unwrap();
    run_to(&mut s, left + 1);
    let mine: Vec<u32> = s
        .shots()
        .iter()
        .filter(|x| x.roster_index == 0)
        .map(|x| x.tick)
        .collect();
    assert_eq!(mine.first(), Some(&left), "it fires on the tick it leaves");
    for t in 1..=left {
        assert_eq!(
            seen(&log, 0, t).results,
            vec![refused(Refusal::Protected)],
            "tick {t}"
        );
    }
    assert!(s.shots().iter().all(|x| x.roster_index == 0));
    assert!(unit(&s, 1, 1).protected);
    assert_eq!(
        seen(&log, 1, left + 1).results,
        vec![refused(Refusal::Protected)]
    );

    // Energy after movement: two Troopers with exactly a B2's 18 after
    // recharge; the one that moves this tick cannot pay, the other can.
    let (one, log) = recorders(
        1,
        UnitChoice::Trooper,
        2,
        |_, v| {
            if v.tick == 1 {
                vec![beam(0, PI)]
            } else {
                Vec::new()
            }
        },
        |k, _| if k == 0 { 1.0 } else { 0.0 },
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    energy_after_recharge(&mut s, 1, 0, 18.0);
    energy_after_recharge(&mut s, 1, 1, 18.0);
    run_to(&mut s, 2);
    assert!(unit(&s, 1, 0).speed > 0.0);
    assert_eq!(seen(&log, 0, 2).results, vec![refused(Refusal::NoEnergy)]);
    assert_eq!(seen(&log, 1, 2).results, fired(1));
}

/// B5.3: ruleset §10.1, "every shot this tick is resolved against the same
/// state"; §4: a hit that takes an active unit to 0 IP stuns it. Two
/// Troopers at 2 IP fire B2s (power 2) at one another on a tick whose draws
/// both succeed: two valid records, both starting `Active`, and two stuns
/// on that tick, whatever the entry order or unit storage. Then one of
/// them, its cooldown long over, fires on its reboot tick (ruleset §4 v9:
/// "it may sense, move and fire on the reboot tick").
#[test]
fn opponents_stun_each_other_on_the_same_tick_and_fire_on_return() {
    let p = BeamAccuracy::ref9().chance(8.0, 27.0, 220.0, 0.0);
    let face = |_: usize, v: &View| -> Vec<FireRequest> {
        let east = v.me.pos.x < 130.0;
        if v.tick == 2 || v.tick == 152 {
            vec![beam(0, if east { 0.0 } else { PI })]
        } else {
            Vec::new()
        }
    };
    // C3 (korg:5562): entry order and unit storage are reversed
    // independently, so the four cases really are four storage orders.
    let make = |seed: u64, reverse_entries: bool, reverse_storage: bool| {
        let (one, _) = recorders(1, UnitChoice::Trooper, 1, face, still);
        let (two, _) = recorders(2, UnitChoice::Trooper, 1, face, still);
        let entries = if reverse_entries {
            vec![two, one]
        } else {
            vec![one, two]
        };
        let mut s = Segment::new_unvalidated(duel_rules(), duel(), entries, seed).unwrap();
        s.script_hits([hit(1, 1, 0, 4), hit(1, 2, 0, 4)]);
        run_to(&mut s, 0);
        if reverse_storage {
            s.units.reverse();
        }
        let first = if reverse_entries != reverse_storage {
            2
        } else {
            1
        };
        assert_eq!(s.units[0].team.0, first, "storage order actually varies");
        s
    };
    let seed = (0..400u64)
        .find(|&seed| {
            let s = make(seed, false, false);
            draw(&s, 2, 1, 0, 0) < p && draw(&s, 2, 2, 0, 0) < p
        })
        .expect("a seed where both roll under p");
    let mut hashes = Vec::new();
    for (reverse_entries, reverse_storage) in
        [(false, false), (true, false), (false, true), (true, true)]
    {
        let mut s = make(seed, reverse_entries, reverse_storage);
        run_to(&mut s, 2);
        assert_eq!(unit(&s, 1, 0).ip, 0);
        let recs: Vec<(u32, u32, bool, Life)> = s
            .hits()
            .iter()
            .map(|h| (h.firer_gate, h.target_gate, h.valid, h.target_life))
            .collect();
        assert_eq!(
            recs,
            vec![(1, 2, true, Life::Active), (2, 1, true, Life::Active)]
        );
        let stuns: Vec<(u32, u32)> = s
            .events()
            .iter()
            .filter(|e| e.change == Change::Stunned)
            .map(|e| (e.tick, e.gate))
            .collect();
        assert_eq!(stuns, vec![(2, 1), (2, 2)]);
        // Both return on 152 (reboot 150); B2 cooldown 30 ran out on 32.
        run_to(&mut s, 152);
        let back: Vec<(u32, u32)> = s
            .shots()
            .iter()
            .filter(|x| x.tick == 152)
            .map(|x| (x.tick, x.gate))
            .collect();
        assert_eq!(back, vec![(152, 1), (152, 2)]);
        hashes.push(s.state_hash());
    }
    assert!(hashes.iter().all(|&h| h == hashes[0]), "{hashes:?}");
}
