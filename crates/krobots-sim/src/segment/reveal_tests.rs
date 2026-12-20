//! Firing reveals and hit reports (WI 5552; ruleset v10 §5.3, §6.1, §6.2,
//! §10.1 step 7 and §10.3; ref-9 §4.9), with the observation parts of the
//! adversarial list in the sprint 003 pre-build review (S21). Each test
//! quotes the rule it checks.

use super::combat_tests::{aim, beam, index, run_to};
use super::firing_tests::lob;
use super::tests::{duel_rules, hit};
use super::*;
use crate::field::{Gate, Inward};
use crate::reference::{heavy, light_mortar, minimum_armed, twin_beam_runner};
use crate::sensing::Observation;
use crate::unit::UnitChoice;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

/// What one controller saw on one call: its gate, roster position, the
/// tick, and its team picture's reveals, hit reports and contacts.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    gate: u32,
    k: usize,
    tick: u32,
    reveals: Vec<FiringReveal>,
    reports: Vec<HitReport>,
    contacts: Vec<Observation>,
    teams_seen: usize,
}

type Looks = Rc<RefCell<Vec<Look>>>;
type Plan = Rc<dyn Fn(usize, &View) -> Vec<FireRequest>>;
type Speed = Rc<dyn Fn(usize, &View) -> f64>;

/// Drives straight at its speed plan's speed, logs its picture and fires by
/// its plan.
struct Eye {
    gate: u32,
    k: usize,
    log: Looks,
    plan: Plan,
    speed: Speed,
}
impl Controller for Eye {
    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        self.log.borrow_mut().push(Look {
            gate: self.gate,
            k: self.k,
            tick: view.tick,
            reveals: view.picture.reveals.clone(),
            reports: view.picture.hit_reports.clone(),
            contacts: view.picture.contacts.clone(),
            teams_seen: view.picture.teams_seen,
        });
        MoveCommand {
            target_speed: (self.speed)(self.k, view),
            turn: 0.0,
        }
    }
    fn fire(&mut self, view: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        (self.plan)(self.k, view)
    }
}
struct Eyes(u32, Looks, Plan, Speed);
impl TeamProgram for Eyes {
    fn name(&self) -> &str {
        "eyes"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        let k = setup.roster_index;
        Box::new(Eye {
            gate: self.0,
            k,
            log: self.1.clone(),
            plan: self.2.clone(),
            speed: self.3.clone(),
        })
    }
}

/// A team of `n` units of one design that log into `log` and fire by
/// `plan`.
fn eyes(
    gate: u32,
    design: UnitChoice,
    n: usize,
    log: &Looks,
    plan: impl Fn(usize, &View) -> Vec<FireRequest> + 'static,
) -> TeamEntry {
    movers(gate, vec![(n, design)], log, plan, |_, _| 0.0)
}

/// A team of the given groups of designs that log into `log`, fire by
/// `plan` and drive straight ahead at the speed `speed` gives.
fn movers(
    gate: u32,
    groups: Vec<(usize, UnitChoice)>,
    log: &Looks,
    plan: impl Fn(usize, &View) -> Vec<FireRequest> + 'static,
    speed: impl Fn(usize, &View) -> f64 + 'static,
) -> TeamEntry {
    TeamEntry {
        entrant: 100 + u64::from(gate),
        gate,
        roster: Roster::from_groups(format!("gate {gate}"), groups),
        program: Box::new(Eyes(gate, log.clone(), Rc::new(plan), Rc::new(speed))),
    }
}

fn holds_fire(_: usize, _: &View) -> Vec<FireRequest> {
    Vec::new()
}

/// A 1000 × 600 field. Gate 1 is at x 100 to 130 with pads at (115, 95),
/// (115, 125) and (115, 155); gates 2 and 3 are far to the east, with three pads each.
/// Tests place units where they need them. Not a valid field.
fn open_field() -> Field {
    let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
    Field {
        name: "open".into(),
        width: 1000.0,
        height: 600.0,
        gates: vec![
            Gate::with_cell_pads(1, rect(100.0, 80.0, 130.0, 170.0), Inward::PlusX, 30.0),
            Gate::with_cell_pads(2, rect(900.0, 80.0, 930.0, 170.0), Inward::MinusX, 30.0),
            Gate::with_cell_pads(3, rect(900.0, 400.0, 930.0, 490.0), Inward::MinusX, 30.0),
        ],
        obstacles: vec![],
    }
}

fn place(s: &mut Segment, gate: u32, k: usize, at: Vec2) {
    let i = index(s, gate, k);
    s.units[i].body.pos = at;
}

fn team(s: &Segment, gate: u32) -> &TeamRun {
    s.teams.iter().find(|t| t.id.0 == gate).expect("a team")
}

fn reveals(s: &Segment, gate: u32) -> Vec<FiringReveal> {
    s.picture(gate).expect("a team").reveals.clone()
}

fn reports(s: &Segment, gate: u32) -> Vec<HitReport> {
    s.picture(gate).expect("a team").hit_reports.clone()
}

fn reveal(tick: u32, x: f64, y: f64) -> FiringReveal {
    FiringReveal {
        tick,
        pos: Vec2::new(x, y),
    }
}

fn report(k: usize, impact_tick: u32, launch_tick: u32, x: f64, y: f64) -> HitReport {
    HitReport {
        roster_index: k,
        impact_tick,
        launch_tick,
        launch_pos: Vec2::new(x, y),
    }
}

/// Unit 0 of the firing team fires emitter 0 west, into the field edge, on
/// each of `ticks`.
fn west_on(ticks: &'static [u32]) -> impl Fn(usize, &View) -> Vec<FireRequest> {
    move |k, v| {
        if k == 0 && ticks.contains(&v.tick) {
            vec![beam(0, PI)]
        } else {
            Vec::new()
        }
    }
}

// ---------------------------------------------------------------- S1 ----

/// WI 5552: "a test shows a shooter outside every sensor's range and arc is
/// revealed inside the reveal radius and not outside it." Ruleset v10 §5.3
/// [council]: "A receiver is an active, unprotected unit whose centre is
/// within the emitter's reveal radius of the firing unit's centre. [...]
/// Range is inclusive. Sensor range, sensor arc, obstacles, launch pads and
/// intervening units have no effect." ref-9 §4.9 [council]: "A centre
/// distance within `1e-9 m` of the firing reveal radius is treated as equal
/// to that radius." A Trooper's B2 reveals within 250 m (ref-8 §4.5); the
/// receiving Trooper's S1 reaches 160 m and its proximity sensor 40 m, so
/// it never sees the shooter. The reveal says exactly the firing tick and
/// the firing unit's centre, arrives at the next tick's observation step,
/// and the firing team gets none of its own.
#[test]
fn a_shooter_beyond_every_sensor_is_revealed_within_the_radius_only() {
    let radius = 250.0;
    for (d, revealed) in [
        (190.0, true),
        (radius, true),
        (radius + 5e-10, true),
        (radius + 2e-9, false),
        (radius + 1.0, false),
    ] {
        let log = Looks::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            open_field(),
            vec![
                eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[1])),
                eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
            ],
            5,
        )
        .unwrap();
        run_to(&mut s, 0);
        place(&mut s, 2, 0, Vec2::new(115.0 + d, 95.0));
        run_to(&mut s, 1);
        assert_eq!(s.shots().len(), 1, "{d}");
        assert_eq!(s.shots()[0].outcome, BeamOutcome::Edge { distance: 115.0 });
        // Recorded on tick 1, not yet delivered.
        let want: Vec<FiringReveal> = if revealed {
            vec![reveal(1, 115.0, 95.0)]
        } else {
            Vec::new()
        };
        assert_eq!(team(&s, 2).picture.pending_combat().0, &want[..], "{d}");
        assert!(reveals(&s, 2).is_empty());
        run_to(&mut s, 2);
        assert_eq!(reveals(&s, 2), want, "{d}");
        assert!(team(&s, 2).picture.pending_combat().0.is_empty());
        // The controller has it on tick 2, before it runs, and has never
        // seen the shooter.
        let tick2 = log
            .borrow()
            .iter()
            .find(|l| l.gate == 2 && l.tick == 2)
            .cloned()
            .unwrap();
        assert_eq!(tick2.reveals, want, "{d}");
        assert!(tick2.contacts.is_empty(), "{d}: {:?}", tick2.contacts);
        // E2: a reveal of a team never observed discovers no team.
        assert_eq!(tick2.teams_seen, 0, "{d}");
        // "The firing team receives no reveal of its own shot."
        assert!(reveals(&s, 1).is_empty());
        assert!(reports(&s, 1).is_empty() && reports(&s, 2).is_empty());
    }
}

/// Ruleset v10 §5.3 [council]: "A team receives at most one reveal per
/// shot, however many of its units receive it. Separate shots give
/// separate reveals, including shots from different emitters on the same
/// unit. The firing team receives no reveal of its own shot." S21: "Two
/// observers detecting the same two shots. Four detections, two reveals."
/// A twin-beam runner fires both B1s (200 m) on tick 1. Gate 2's two units
/// are both inside the radius; gate 3's one unit is outside it; the
/// runner's teammate is inside it.
#[test]
fn two_observers_of_two_shots_give_two_reveals() {
    let log = Looks::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        open_field(),
        vec![
            eyes(1, twin_beam_runner(), 2, &log, |k, v| {
                if k == 0 && v.tick == 1 {
                    vec![beam(0, PI), beam(1, PI)]
                } else {
                    Vec::new()
                }
            }),
            eyes(2, UnitChoice::Trooper, 2, &log, holds_fire),
            eyes(3, UnitChoice::Trooper, 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(300.0, 95.0)); // 185 m
    place(&mut s, 2, 1, Vec2::new(265.0, 195.0)); // 180.3 m
    place(&mut s, 3, 0, Vec2::new(115.0, 400.0)); // 305 m
    run_to(&mut s, 2);
    assert_eq!(s.shots().len(), 2);
    assert_eq!(
        reveals(&s, 2),
        vec![reveal(1, 115.0, 95.0), reveal(1, 115.0, 95.0)]
    );
    assert!(reveals(&s, 3).is_empty());
    assert!(reveals(&s, 1).is_empty());
}

/// Ruleset v10 §5.3 [council]: "A miss, a blocked beam, a beam foul and a
/// lob that eventually lands off the field all give the ordinary firing
/// reveal. A refused request gives none. A lob gives its reveal at launch
/// only." And: "A beam foul, a miss, a refused request or an invalid hit
/// generates no hit report."
#[test]
fn every_launched_shot_reveals_whatever_it_meets_and_a_refusal_does_not() {
    let make = |seed: u64, gate1: TeamEntry| {
        let log = Looks::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            open_field(),
            vec![gate1, eyes(2, UnitChoice::Trooper, 1, &log, holds_fire)],
            seed,
        )
        .unwrap();
        run_to(&mut s, 0);
        place(&mut s, 2, 0, Vec2::new(300.0, 95.0));
        s
    };
    let log = Looks::default();

    // The field edge, and two malformed requests that are refused.
    let mut s = make(
        5,
        eyes(1, UnitChoice::Trooper, 1, &log, |_, v| match v.tick {
            1 => vec![beam(0, PI)],
            2 => vec![beam(3, PI), lob(300.0, 95.0)],
            _ => Vec::new(),
        }),
    );
    run_to(&mut s, 3);
    assert_eq!(s.shots().len(), 1);
    assert_eq!(reveals(&s, 2), vec![reveal(1, 115.0, 95.0)]);

    // A foul on a teammate standing in the line of fire: a reveal, and the
    // teammate gets no report.
    let mut s = make(
        5,
        eyes(1, UnitChoice::Trooper, 2, &log, |k, v| {
            if k == 0 && v.tick == 1 {
                vec![beam(
                    0,
                    aim(Vec2::new(115.0, 95.0), Vec2::new(115.0, 125.0)),
                )]
            } else {
                Vec::new()
            }
        }),
    );
    run_to(&mut s, 2);
    assert!(matches!(
        s.shots()[0].outcome,
        BeamOutcome::Foul {
            roster_index: 1,
            ..
        }
    ));
    assert_eq!(reveals(&s, 2), vec![reveal(1, 115.0, 95.0)]);
    assert!(reports(&s, 1).is_empty() && reports(&s, 2).is_empty());

    // An enemy met and rolled against: one reveal whether the roll hits or
    // misses; a report only for the hit.
    let toward = aim(Vec2::new(115.0, 95.0), Vec2::new(300.0, 95.0));
    let (mut hits, mut misses) = (0, 0);
    for seed in 0..40 {
        let mut s = make(
            seed,
            eyes(1, UnitChoice::Trooper, 1, &log, move |_, v| {
                if v.tick == 1 {
                    vec![beam(0, toward)]
                } else {
                    Vec::new()
                }
            }),
        );
        run_to(&mut s, 2);
        assert_eq!(reveals(&s, 2), vec![reveal(1, 115.0, 95.0)]);
        match s.shots()[0].outcome {
            BeamOutcome::Hit { .. } => {
                hits += 1;
                assert_eq!(reports(&s, 2), vec![report(0, 1, 1, 115.0, 95.0)]);
            }
            BeamOutcome::Miss { .. } => {
                misses += 1;
                assert!(reports(&s, 2).is_empty());
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(hits > 0 && misses > 0, "{hits} hits, {misses} misses");

    // A lob aimed at the field boundary that scatters off the field: one
    // reveal at launch (L1: 500 m), nothing more when it comes down.
    let mut off_field = 0;
    for seed in 0..40 {
        let mut s = make(
            seed,
            eyes(1, light_mortar(), 1, &log, |_, v| {
                if v.tick == 1 {
                    vec![lob(315.0, 0.0)]
                } else {
                    Vec::new()
                }
            }),
        );
        run_to(&mut s, 2);
        assert_eq!(s.lobs().len(), 1);
        assert_eq!(reveals(&s, 2), vec![reveal(1, 115.0, 95.0)]);
        if s.lobs()[0].impact.y >= 0.0 {
            continue;
        }
        off_field += 1;
        run_to(&mut s, 45);
        assert!(s.in_flight().is_empty(), "it landed on tick 41");
        assert_eq!(reveals(&s, 2), vec![reveal(1, 115.0, 95.0)]);
        assert!(s.hits().is_empty());
    }
    assert!(off_field > 0);
}

/// Ruleset §5.3 [council]: "Only a unit that is active and unprotected at
/// the moment of launch receives a reveal." ref-8 §2.1: while protected a
/// unit "cannot sense, receive firing reveals, be tagged or fire". The
/// receiver deploys on tick 0 and stays in its gate, protected until the
/// start of tick 60; the shooter left its own gate, so its protection
/// lapsed in step 4 of tick 1 and it fires on ticks 1 and 60.
#[test]
fn a_protected_unit_receives_no_reveal() {
    let mut rules = Rules::ref9();
    rules.params.deployment_interval = 0;
    let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
    let field = Field {
        name: "near".into(),
        width: 1000.0,
        height: 600.0,
        gates: vec![
            Gate::with_cell_pads(1, rect(100.0, 80.0, 130.0, 140.0), Inward::PlusX, 30.0),
            Gate::with_cell_pads(2, rect(300.0, 80.0, 330.0, 140.0), Inward::MinusX, 30.0),
        ],
        obstacles: vec![],
    };
    let log = Looks::default();
    let mut s = Segment::new_unvalidated(
        rules,
        field,
        vec![
            eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[1, 60])),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 1, 0, Vec2::new(150.0, 95.0));
    run_to(&mut s, 2);
    assert_eq!(s.shots().len(), 1, "the shooter is no longer protected");
    assert!(s.units().iter().any(|u| u.gate == 2 && u.protected));
    assert!(reveals(&s, 2).is_empty());
    run_to(&mut s, 61);
    assert_eq!(s.shots().len(), 2);
    assert_eq!(reveals(&s, 2), vec![reveal(60, 150.0, 95.0)]);
}

/// Ruleset §5.3 [council]: "Stunned, disabled and protected units receive
/// nothing [...]. A receiver stunned later in the same tick keeps what it
/// received." v10 §5.3: "Use both centres and both units' states after
/// movement in step 5, before any combat state changes." v10 §6.1:
/// "Delivery does not depend on whether a receiving unit is still active or
/// whether any controller runs that tick." S21: "A receiver eligible at
/// launch and disabled in step 6." Gate 2's only unit is stunned by a
/// scripted hit on tick 1 (the shot on tick 1 is still revealed, though no
/// controller of gate 2 runs on tick 2), is still stunned for the shot on
/// tick 31, reboots on 151 with no reboot left, and is disabled from active
/// on tick 160 by another scripted hit, in step 6 of the tick it receives
/// the shot fired on 160. Gate 3's unit, some 860 m away and outside every
/// reveal radius, keeps a third team in contention, so the segment does not
/// end with gate 2 and the tick-160 reveal is delivered on 161 (E1).
#[test]
fn a_receiver_counts_as_it_was_at_launch() {
    let log = Looks::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        open_field(),
        vec![
            eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[1, 31, 160])),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
            eyes(3, UnitChoice::Trooper, 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    s.script_hits([hit(1, 2, 0, 6), hit(160, 2, 0, 3)]);
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(300.0, 95.0));
    run_to(&mut s, 2);
    assert!(matches!(
        s.units().iter().find(|u| u.gate == 2).unwrap().life,
        Life::Stunned { since: 1 }
    ));
    assert!(!log.borrow().iter().any(|l| l.gate == 2 && l.tick == 2));
    assert_eq!(reveals(&s, 2), vec![reveal(1, 115.0, 95.0)]);
    run_to(&mut s, 32);
    assert_eq!(s.shots().len(), 2);
    assert_eq!(reveals(&s, 2).len(), 1, "a stunned unit receives nothing");
    run_to(&mut s, 161);
    assert_eq!(s.shots().len(), 3);
    assert_eq!(
        s.events().last().map(|e| (e.tick, e.change)),
        Some((160, Change::Disabled { from_active: true }))
    );
    assert_eq!(
        reveals(&s, 2),
        vec![reveal(1, 115.0, 95.0), reveal(160, 115.0, 95.0)]
    );
}

/// E1 (handoff 5569), ruleset v10 §10.1: events on the final tick "are
/// recorded for the result and replay and cause no further observation
/// step". A ten-tick segment: on its last tick, 9, gate 1 fires west (a
/// reveal for gate 2, 185 m east of it) and a lob from gate 3's twin mortar
/// lands on gate 2's unit (a valid hit, so a report). Both stay pending:
/// never delivered, not in the summary, and no controller runs on tick 10.
#[test]
fn observations_from_the_final_tick_stay_pending() {
    let log = Looks::default();
    let mut rules = duel_rules();
    rules.params.segment_ticks = 10;
    let mut s = Segment::new_unvalidated(
        rules,
        open_field(),
        vec![
            eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[9])),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
            eyes(3, twin_mortar(), 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(300.0, 95.0));
    land(
        &mut s,
        9,
        (3, 0, 0),
        2,
        Vec2::new(500.0, 300.0),
        Vec2::new(300.0, 95.0),
    );
    run_to(&mut s, 9);
    assert!(s.finished());
    assert_eq!(s.tick(), 10);
    let ending = s.ending().expect("ended");
    assert_eq!((ending.reason, ending.last_tick), (EndReason::TickLimit, 9));
    assert_eq!(s.hits().iter().filter(|h| h.valid).count(), 1);
    // F9: the result API reads them, apart from `Picture` and `View`.
    let pending = s.pending_observations(2).expect("gate 2");
    assert_eq!(pending.0, &[reveal(9, 115.0, 95.0)][..]);
    assert_eq!(pending.1, &[report(0, 9, 2, 500.0, 300.0)][..]);
    assert_eq!(pending, team(&s, 2).picture.pending_combat());
    assert!(s.pending_observations(7).is_none());
    assert!(reveals(&s, 2).is_empty() && reports(&s, 2).is_empty());
    let summary = s.teams().into_iter().find(|t| t.gate == 2).unwrap();
    assert_eq!((summary.reveals, summary.hit_reports), (0, 0));
    assert!(log.borrow().iter().all(|l| l.tick <= 9));
    assert!(log.borrow().iter().any(|l| l.tick == 9));
}

// ------------------------------------------------------------ S3, S4 ----

/// Two light mortars on one hull, emitters 0 and 1 (E5: synthetic lobs
/// name emitters their firing units really have).
fn twin_mortar() -> UnitChoice {
    use crate::catalogue::{Chassis, ComponentId::*};
    use crate::unit::{CustomDesign, Part};
    UnitChoice::Custom(CustomDesign::new(
        "Twin mortar",
        Chassis::L,
        vec![Part::new(D1), Part::new(P2), Part::new(L1), Part::new(L1)],
    ))
}

/// Puts a lob in the air that lands on `lands_on` at `at`, as fired by
/// `(gate, roster, emitter)` on `tick` from `from`. Power 2, blast 20 m.
fn land(
    s: &mut Segment,
    lands_on: u32,
    firer: (u32, usize, usize),
    tick: u32,
    from: Vec2,
    at: Vec2,
) {
    // The named emitter must really be a lob on that unit (E5, F6), and
    // the shot has its power and blast.
    let spec = &s
        .teams
        .iter()
        .find(|t| t.id.0 == firer.0)
        .expect("a team")
        .roster
        .units[firer.1];
    let Emitter::Lob(_, l) = spec.emitters[firer.2] else {
        panic!(
            "({}, {}, {}) is not a lob emitter",
            firer.0, firer.1, firer.2
        );
    };
    s.in_flight.push(LobShot {
        tick,
        lands_on,
        gate: firer.0,
        roster_index: firer.1,
        emitter: firer.2,
        from,
        aim: at,
        launch_distance: 300.0,
        impact: at,
        power: l.power,
        blast_radius: l.blast_radius,
    });
    s.in_flight.sort_by_key(LobShot::key);
}

/// Ruleset v10 §5.3 [council]: "Each valid weapon hit generates one hit
/// report for the team of the unit hit. The report contains exactly that
/// unit's friendly roster position, the impact tick, the shot's launch tick
/// and the firing unit's centre at launch. [...] This includes friendly lob
/// hits, including self-hits. A single lob hitting several units generates
/// one report per unit hit. Separate simultaneous hits on the same unit
/// generate separate reports, even when their report contents are
/// identical. [...] A team whose own lob hits one of its units receives
/// that unit's ordinary hit report. [...] an invalid hit generates no hit
/// report." v10 §6.1: "Order each history by delivery tick, then by its
/// disclosed contents: launch tick, launch x, launch y, and, for hit
/// reports, friendly roster position. Preserve the multiplicity of
/// identical records." S21: "Identical report payloads from distinct
/// shots. Both reports retained."
///
/// Three lobs land together on tick 5 on a knot of units: two of gate 2's,
/// one of gate 2's that a scripted hit stunned on tick 1 (inside its grace,
/// so its hits are not valid), and gate 1's unit 1. Lob A was launched on
/// tick 2 from (900, 10) by gate 1's unit 0; lob C is A's twin from the
/// same unit's other emitter; lob B was launched on tick 1 from (20, 20) by
/// gate 1's unit 1, the unit it hits.
#[test]
fn hit_reports_go_to_the_team_hit_one_for_each_valid_hit() {
    let run = |rev_entries: bool, rev_storage: bool| {
        let log = Looks::default();
        let mut entries = vec![
            movers(
                1,
                vec![(1, twin_mortar()), (1, light_mortar())],
                &log,
                holds_fire,
                |_, _| 0.0,
            ),
            eyes(2, minimum_armed(), 3, &log, holds_fire),
        ];
        if rev_entries {
            entries.reverse();
        }
        let mut s = Segment::new_unvalidated(duel_rules(), open_field(), entries, 5).unwrap();
        s.script_hits([hit(1, 2, 2, 6)]);
        run_to(&mut s, 0);
        if rev_storage {
            s.units.reverse();
        }
        let at = Vec2::new(500.0, 300.0);
        place(&mut s, 2, 0, at);
        place(&mut s, 2, 1, at + Vec2::new(17.0, 0.0));
        place(&mut s, 2, 2, at + Vec2::new(0.0, 17.0));
        place(&mut s, 1, 1, at - Vec2::new(17.0, 0.0));
        land(&mut s, 5, (1, 0, 0), 2, Vec2::new(900.0, 10.0), at);
        land(&mut s, 5, (1, 1, 0), 1, Vec2::new(20.0, 20.0), at);
        land(&mut s, 5, (1, 0, 1), 2, Vec2::new(900.0, 10.0), at);
        run_to(&mut s, 5);
        assert!(reports(&s, 2).is_empty(), "not before tick 6");
        // The stunned unit's three hits are recorded, and are not valid.
        let invalid = s
            .hits()
            .iter()
            .filter(|h| h.target_gate == 2 && h.target_roster_index == 2)
            .map(|h| h.valid)
            .collect::<Vec<_>>();
        assert_eq!(invalid, vec![false; 3]);
        run_to(&mut s, 6);
        (reports(&s, 1), reports(&s, 2), s.state_hash())
    };
    let (one, two, hash) = run(false, false);
    assert_eq!(
        two,
        vec![
            report(0, 5, 1, 20.0, 20.0),
            report(1, 5, 1, 20.0, 20.0),
            report(0, 5, 2, 900.0, 10.0),
            report(0, 5, 2, 900.0, 10.0),
            report(1, 5, 2, 900.0, 10.0),
            report(1, 5, 2, 900.0, 10.0),
        ]
    );
    assert_eq!(
        one,
        vec![
            report(1, 5, 1, 20.0, 20.0),
            report(1, 5, 2, 900.0, 10.0),
            report(1, 5, 2, 900.0, 10.0),
        ]
    );
    for (e, st) in [(true, false), (false, true), (true, true)] {
        assert_eq!(run(e, st), (one.clone(), two.clone(), hash), "{e} {st}");
    }
}

/// S1: "One useful regression is a B3 hitting an L chassis whose centre is
/// 310 m away. Its near boundary is within weapon range, while its centre
/// is outside reveal range. The target team receives a hit report but need
/// not receive a reveal." And v10 §5.3: "A firing reveal and a hit report
/// are independent observations. Receiving either does not suppress,
/// replace or link the other." Two Heavies (L, radius 12, B3: 300 m range
/// and 300 m reveal radius, S2 front 260 m), 310 m apart.
#[test]
fn a_b3_hit_at_310_m_gives_a_report_and_no_reveal() {
    let mut hit_seen = false;
    for seed in 0..40 {
        let log = Looks::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            open_field(),
            vec![
                eyes(1, heavy(), 1, &log, |_, v| {
                    if v.tick == 1 {
                        vec![beam(0, 0.0)]
                    } else {
                        Vec::new()
                    }
                }),
                eyes(2, heavy(), 1, &log, holds_fire),
            ],
            seed,
        )
        .unwrap();
        run_to(&mut s, 0);
        place(&mut s, 2, 0, Vec2::new(115.0 + 310.0, 95.0));
        run_to(&mut s, 2);
        assert!(reveals(&s, 2).is_empty());
        match s.shots()[0].outcome {
            BeamOutcome::Hit { distance, .. } => {
                assert!((distance - 298.0).abs() < 1e-9);
                hit_seen = true;
                assert_eq!(reports(&s, 2), vec![report(0, 1, 1, 115.0, 95.0)]);
                let p = log
                    .borrow()
                    .iter()
                    .find(|l| l.gate == 2 && l.tick == 2)
                    .cloned();
                let p = p.unwrap();
                assert!(p.contacts.is_empty() && p.reveals.is_empty());
                assert_eq!(p.teams_seen, 0, "a report discovers no team");
                assert_eq!(p.reports.len(), 1);
                break;
            }
            BeamOutcome::Miss { .. } => assert!(reports(&s, 2).is_empty()),
            other => panic!("{other:?}"),
        }
    }
    assert!(hit_seen);
}

/// Ruleset v9 §5.3 [council]: "Firing reveals and hit reports are separate
/// event observations. They do not create, refresh, identify or otherwise
/// modify ordinary unit contacts." S21: "A reveal and an ordinary
/// observation of the same enemy on the delivery tick." Gate 2's Trooper
/// faces the shooter 100 m away, inside its S1, so it holds the shooter as
/// an ordinary contact throughout. With and without the shooter firing,
/// every contact list it sees is the same; the reveals sit beside them.
#[test]
fn a_reveal_leaves_ordinary_contacts_alone() {
    let run = |fire: bool| {
        let log = Looks::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            open_field(),
            vec![
                eyes(1, UnitChoice::Trooper, 1, &log, move |_, v| {
                    if fire && v.tick % 30 == 1 {
                        vec![beam(0, PI)]
                    } else {
                        Vec::new()
                    }
                }),
                eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
            ],
            5,
        )
        .unwrap();
        run_to(&mut s, 0);
        place(&mut s, 2, 0, Vec2::new(215.0, 95.0));
        run_to(&mut s, 70);
        let mine: Vec<Look> = log
            .borrow()
            .iter()
            .filter(|l| l.gate == 2)
            .cloned()
            .collect();
        (mine, s.picture(2).unwrap().clone())
    };
    let (firing, picture) = run(true);
    let (quiet, _) = run(false);
    assert_eq!(firing.len(), quiet.len());
    for (a, b) in firing.iter().zip(&quiet) {
        assert_eq!(a.contacts, b.contacts, "tick {}", a.tick);
        assert!(b.reveals.is_empty());
    }
    // On tick 2 the shooter is both an ordinary contact (seen this tick)
    // and the source of a reveal from tick 1.
    let on2 = firing.iter().find(|l| l.tick == 2).unwrap();
    assert_eq!(on2.contacts.len(), 1);
    assert_eq!(on2.contacts[0].tick, 2);
    assert_eq!(on2.reveals, vec![reveal(1, 115.0, 95.0)]);
    assert_eq!(
        picture.reveals,
        vec![
            reveal(1, 115.0, 95.0),
            reveal(31, 115.0, 95.0),
            reveal(61, 115.0, 95.0)
        ]
    );
}

/// E2 (checkpoint 1 review): a reveal must not refresh a contact that has
/// gone stale. Ruleset v9 §5.3 [council]: reveals "do not create, refresh,
/// identify or otherwise modify ordinary unit contacts." Gate 2's Trooper
/// sees the shooter 100 m away on ticks 0 and 1; it is then moved to
/// 240 m, beyond its S1's 160 m but inside the B2's 250 m reveal radius.
/// The shooter fires on tick 5; on tick 6 the reveal arrives and the
/// contact still says exactly what it said when last observed, on tick 1.
#[test]
fn a_reveal_does_not_refresh_a_stale_contact() {
    let log = Looks::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        open_field(),
        vec![
            eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[5])),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(215.0, 95.0));
    run_to(&mut s, 1);
    let before = s.picture(2).unwrap().contacts.clone();
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].tick, 1);
    place(&mut s, 2, 0, Vec2::new(355.0, 95.0));
    run_to(&mut s, 6);
    let after = s.picture(2).unwrap();
    assert_eq!(after.reveals, vec![reveal(5, 115.0, 95.0)]);
    assert_eq!(
        after.contacts, before,
        "position, velocity, state and tick unchanged"
    );
    assert_eq!(after.teams_seen, 1);
}

/// E3 (checkpoint 1 review): eligibility is measured after movement.
/// Ruleset v10 §5.3 [council]: "Use both centres and both units' states
/// after movement in step 5". A B2 reveals within 250 m. Each case starts
/// a unit at 1 m/tick and lets it drive 1 m in step 4 of the firing tick:
///
/// - a receiver 250.5 m away driving 1 m toward the shooter is revealed to;
/// - one 249.5 m away driving 1 m away is not;
/// - a shooter driving 1 m toward a receiver 250.5 m away reveals itself,
///   and the reveal gives its centre after movement;
/// - one driving 1 m away from a receiver 249.5 m away does not.
///
/// A wall (a disc of radius 30 m) stands between them in every case:
/// obstacles make no difference.
#[test]
fn reveal_range_is_measured_after_movement() {
    let shooter = Vec2::new(200.0, 300.0);
    // (receiver start x offset, which unit moves, its heading, revealed)
    let cases = [
        (250.5, 2, PI, Some(shooter)),
        (249.5, 2, 0.0, None),
        (250.5, 1, 0.0, Some(shooter + Vec2::new(1.0, 0.0))),
        (249.5, 1, PI, None),
    ];
    for (offset, mover, heading, want) in cases {
        let log = Looks::default();
        let mut field = open_field();
        field.obstacles.push(crate::field::Obstacle {
            number: 1,
            shape: crate::geom::Shape::Circle(Circle {
                centre: Vec2::new(325.0, 300.0),
                radius: 30.0,
            }),
        });
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            field,
            vec![
                movers(
                    1,
                    vec![(1, UnitChoice::Trooper)],
                    &log,
                    |_, v| {
                        if v.tick == 1 {
                            vec![beam(0, PI / 2.0)]
                        } else {
                            Vec::new()
                        }
                    },
                    move |_, v| if v.tick == 1 && mover == 1 { 1.0 } else { 0.0 },
                ),
                movers(
                    2,
                    vec![(1, UnitChoice::Trooper)],
                    &log,
                    holds_fire,
                    move |_, v| if v.tick == 1 && mover == 2 { 1.0 } else { 0.0 },
                ),
            ],
            5,
        )
        .unwrap();
        run_to(&mut s, 0);
        place(&mut s, 1, 0, shooter);
        place(&mut s, 2, 0, shooter + Vec2::new(offset, 0.0));
        let i = index(&s, mover, 0);
        let b = &mut s.units[i].body;
        b.heading = heading;
        b.speed = 1.0;
        b.velocity = Vec2::from_heading(heading);
        let j = index(&s, 3 - mover, 0);
        s.units[j].body.heading = PI / 2.0;
        run_to(&mut s, 1);
        let moved = s.units().into_iter().find(|u| u.gate == mover).unwrap().pos;
        let start = if mover == 1 {
            shooter
        } else {
            shooter + Vec2::new(offset, 0.0)
        };
        assert!(
            (moved.dist(start) - 1.0).abs() < 1e-9,
            "{offset} {mover}: moved {}",
            moved.dist(start)
        );
        run_to(&mut s, 2);
        assert_eq!(s.shots().len(), 1);
        assert_eq!(s.shots()[0].from, want.unwrap_or(s.shots()[0].from));
        let got: Vec<FiringReveal> = want.map(|p| reveal(1, p.x, p.y)).into_iter().collect();
        assert_eq!(reveals(&s, 2), got, "{offset} {mover}");
    }
}

/// E4 (checkpoint 1 review): the delivered order is fixed by the disclosed
/// fields alone, and is not merely stable under reordering. Ruleset v10
/// §6.1 [council]: "Order each history by delivery tick, then by its
/// disclosed contents: launch tick, launch x, launch y, and, for hit
/// reports, friendly roster position."
///
/// On tick 1 role A's Trooper fires from (300, 200), the larger x, and role
/// B's two Troopers from (200, 250) and (200, 150), the smaller x, one pair
/// with equal x and different y. On tick 5 two lobs land together on gate
/// 2's receiver: role A's mortar launched one on tick 2 from (900, 10), the
/// larger x, and role B's mortar one on tick 3 from (20, 20). The lists are
/// written out in full. Then gates 1 and 3 exchange roles: every disclosed
/// field is the same, only the hidden firing teams differ, and gate 2's
/// controller sees identical combat histories on every tick.
#[test]
fn observation_order_is_fixed_by_disclosed_fields_alone() {
    let run = |a: u32, b: u32| {
        let log = Looks::default();
        let spots = move |gate: u32, k: usize| -> Vec2 {
            match (gate == a, k) {
                (true, 0) => Vec2::new(300.0, 200.0),
                (true, 1) => Vec2::new(300.0, 500.0),
                (false, 0) => Vec2::new(200.0, 250.0),
                (false, 1) => Vec2::new(200.0, 150.0),
                _ => Vec2::new(200.0 + 50.0 * k as f64, 560.0),
            }
        };
        let fire_as = move |gate: u32| {
            move |k: usize, v: &View| -> Vec<FireRequest> {
                let shoots = if gate == a { k == 0 } else { k < 2 };
                if v.tick == 1 && shoots {
                    vec![beam(0, PI / 2.0)]
                } else {
                    Vec::new()
                }
            }
        };
        let roster = || vec![(2, UnitChoice::Trooper), (1, light_mortar())];
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            open_field(),
            vec![
                movers(1, roster(), &log, fire_as(1), |_, _| 0.0),
                eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
                movers(3, roster(), &log, fire_as(3), |_, _| 0.0),
            ],
            5,
        )
        .unwrap();
        run_to(&mut s, 0);
        for gate in [1, 3] {
            for k in 0..3 {
                place(&mut s, gate, k, spots(gate, k));
            }
        }
        let receiver = Vec2::new(250.0, 220.0);
        place(&mut s, 2, 0, receiver);
        land(&mut s, 5, (a, 2, 0), 2, Vec2::new(900.0, 10.0), receiver);
        land(&mut s, 5, (b, 2, 0), 3, Vec2::new(20.0, 20.0), receiver);
        run_to(&mut s, 7);
        let seen: Vec<Look> = log
            .borrow()
            .iter()
            .filter(|l| l.gate == 2)
            .cloned()
            .collect();
        seen
    };
    let one = run(1, 3);
    let last = one.last().unwrap();
    assert_eq!(
        last.reveals,
        vec![
            reveal(1, 200.0, 150.0),
            reveal(1, 200.0, 250.0),
            reveal(1, 300.0, 200.0),
        ]
    );
    assert_eq!(
        last.reports,
        vec![report(0, 5, 2, 900.0, 10.0), report(0, 5, 3, 20.0, 20.0)]
    );
    // Ordinary sensing legitimately differs (the teams it sees are
    // labelled in discovery order); the combat histories may not.
    let histories = |looks: &[Look]| -> Vec<(u32, Vec<FiringReveal>, Vec<HitReport>)> {
        looks
            .iter()
            .map(|l| (l.tick, l.reveals.clone(), l.reports.clone()))
            .collect()
    };
    let other = run(3, 1);
    assert_eq!(histories(&other), histories(&one));
}

// --------------------------------------------------------------- S21 ----

/// Ruleset v10 §10.3 [council]: "Construct observation records using only
/// their permitted fields. Canonicalize their order using those fields
/// before publication. [...] No calculation may depend on the first unit,
/// contributor, team or observer encountered." S21: "Check intermediate
/// observations as well as final hashes."
///
/// Three teams shoot whenever they can: two twin-beam runners (gate 1) and
/// three minimum-armed units (gate 3) face each other 100 m apart and
/// beam each other, and two light mortars (gate 2) shell both lines from
/// 250 m away. Every controller's view of its team's reveals, hit reports
/// and contacts on every tick, and the final hash, are the same with the
/// entries reversed, the engine's unit storage shuffled before every tick,
/// and the field's gate array reversed.
#[test]
fn combat_observations_ignore_every_order_on_every_tick() {
    let spots = |gate: u32, k: usize| -> Vec2 {
        match gate {
            1 => Vec2::new(450.0, 280.0 + 40.0 * k as f64),
            2 => Vec2::new(480.0 + 40.0 * k as f64, 450.0),
            _ => Vec2::new(550.0, 270.0 + 30.0 * k as f64),
        }
    };
    let beams_at = move |target: u32| {
        move |k: usize, v: &View| -> Vec<FireRequest> {
            let to = if k == 2 {
                spots(2, 0)
            } else {
                spots(target, k)
            };
            (0..v.spec.emitters.len())
                .map(|e| beam(e, aim(v.me.pos, to) + 0.01 * e as f64))
                .collect()
        }
    };
    let shells = move |k: usize, _: &View| -> Vec<FireRequest> {
        let to = spots(if k == 0 { 1 } else { 3 }, 0);
        vec![lob(to.x, to.y + 20.0)]
    };
    let run = |rev_entries: bool, unit_key: Option<u64>, rev_gates: bool| {
        let log = Looks::default();
        let mut entries = vec![
            eyes(1, twin_beam_runner(), 2, &log, beams_at(3)),
            eyes(2, light_mortar(), 2, &log, shells),
            eyes(3, minimum_armed(), 3, &log, beams_at(1)),
        ];
        if rev_entries {
            entries.reverse();
        }
        let mut field = open_field();
        if rev_gates {
            field.gates.reverse();
        }
        let mut s = Segment::new_unvalidated(duel_rules(), field, entries, 11).unwrap();
        run_to(&mut s, 0);
        for (gate, n) in [(1, 2), (2, 2), (3, 3)] {
            for k in 0..n {
                place(&mut s, gate, k, spots(gate, k));
            }
        }
        while s.tick() <= 150 {
            if let Some(key) = unit_key {
                s.permute_units(key ^ u64::from(s.tick()));
            }
            s.step();
        }
        let mut looks = log.borrow().clone();
        looks.sort_by_key(|l| (l.tick, l.gate, l.k));
        (looks, s.state_hash())
    };
    let (looks, hash) = run(false, None, false);
    for gate in 1..=3 {
        let last = looks.iter().rfind(|l| l.gate == gate).unwrap();
        assert!(!last.reveals.is_empty(), "gate {gate} saw no reveal");
        assert!(!last.reports.is_empty(), "gate {gate} got no report");
    }
    for (e, key, g) in [
        (true, None, false),
        (false, Some(0x5eed), false),
        (false, None, true),
        (true, Some(7), true),
    ] {
        let (other, other_hash) = run(e, key, g);
        assert_eq!(other.len(), looks.len());
        for (a, b) in other.iter().zip(&looks) {
            assert_eq!(a, b, "{e} {key:?} {g}");
        }
        assert_eq!(other_hash, hash, "{e} {key:?} {g}");
    }
}

/// Ruleset v10 §10.3 [council]: "Include pending and delivered
/// observations [...] in the deterministic state comparison." S21:
/// "Independent hash mutations of a pending report [...]". Each of a
/// pending reveal, a pending report, a delivered reveal and a delivered
/// report, changed alone, changes the hash.
#[test]
fn the_hash_covers_pending_and_delivered_combat_observations() {
    let log = Looks::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        open_field(),
        vec![
            movers(
                1,
                vec![(1, UnitChoice::Trooper), (1, light_mortar())],
                &log,
                west_on(&[1, 31]),
                |_, _| 0.0,
            ),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(300.0, 95.0));
    // The light mortar's (gate 1, roster 1, emitter 0) two shots, launched
    // on distinct ticks so they are distinct sources (F6).
    land(
        &mut s,
        1,
        (1, 1, 0),
        0,
        Vec2::new(1.0, 1.0),
        Vec2::new(300.0, 95.0),
    );
    land(
        &mut s,
        31,
        (1, 1, 0),
        1,
        Vec2::new(2.0, 2.0),
        Vec2::new(300.0, 95.0),
    );
    run_to(&mut s, 31);
    // Delivered: the tick-1 reveal and report. Pending: tick 31's.
    assert_eq!(reveals(&s, 2).len(), 1);
    assert_eq!(reports(&s, 2).len(), 1);
    let pending = team(&s, 2).picture.pending_combat();
    assert_eq!((pending.0.len(), pending.1.len()), (1, 1));
    let base = s.state_hash();
    let gate2 = s.teams.iter().position(|t| t.id.0 == 2).unwrap();
    for which in 0..4 {
        let saved = s.teams[gate2].picture.clone();
        {
            let (pr, pp, dr, dp) = s.teams[gate2].picture.combat_mut();
            match which {
                0 => pr[0].pos.x += 1.0,
                1 => pp[0].roster_index += 1,
                2 => dr[0].tick += 1,
                _ => dp[0].launch_tick += 1,
            }
        }
        assert_ne!(s.state_hash(), base, "mutation {which}");
        s.teams[gate2].picture = saved;
        assert_eq!(s.state_hash(), base);
    }
}
