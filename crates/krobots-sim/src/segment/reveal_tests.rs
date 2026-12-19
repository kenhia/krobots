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
}

type Looks = Rc<RefCell<Vec<Look>>>;
type Plan = Rc<dyn Fn(usize, &View) -> Vec<FireRequest>>;

/// Stands still, logs its picture and fires by its plan.
struct Eye {
    gate: u32,
    k: usize,
    log: Looks,
    plan: Plan,
}
impl Controller for Eye {
    fn command(&mut self, view: &View) -> MoveCommand {
        self.log.borrow_mut().push(Look {
            gate: self.gate,
            k: self.k,
            tick: view.tick,
            reveals: view.picture.reveals.clone(),
            reports: view.picture.hit_reports.clone(),
            contacts: view.picture.contacts.clone(),
        });
        MoveCommand::default()
    }
    fn fire(&mut self, view: &View) -> Vec<FireRequest> {
        (self.plan)(self.k, view)
    }
}
struct Eyes(u32, Looks, Plan);
impl TeamProgram for Eyes {
    fn name(&self) -> &str {
        "eyes"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, k: usize, _: &UnitSpec) -> Box<dyn Controller> {
        Box::new(Eye {
            gate: self.0,
            k,
            log: self.1.clone(),
            plan: self.2.clone(),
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
    TeamEntry {
        entrant: 100 + u64::from(gate),
        gate,
        roster: Roster::from_groups(format!("gate {gate}"), vec![(n, design)]),
        program: Box::new(Eyes(gate, log.clone(), Rc::new(plan))),
    }
}

fn holds_fire(_: usize, _: &View) -> Vec<FireRequest> {
    Vec::new()
}

/// A 1000 × 600 field. Gate 1 is at x 100 to 130 with pads at (115, 95)
/// and (115, 125); gates 2 and 3 are far to the east, with three pads each.
/// Tests place units where they need them. Not a valid field.
fn open_field() -> Field {
    let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
    Field {
        name: "open".into(),
        width: 1000.0,
        height: 600.0,
        gates: vec![
            Gate::with_cell_pads(1, rect(100.0, 80.0, 130.0, 140.0), Inward::PlusX, 30.0),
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
    let mut rules = Rules::ref8();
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
/// the shot fired on 160.
#[test]
fn a_receiver_counts_as_it_was_at_launch() {
    let log = Looks::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        open_field(),
        vec![
            eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[1, 31, 160])),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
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

// ------------------------------------------------------------ S3, S4 ----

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
        power: 2,
        blast_radius: 20.0,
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
            eyes(1, UnitChoice::Trooper, 2, &log, holds_fire),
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
            eyes(1, UnitChoice::Trooper, 1, &log, west_on(&[1, 31])),
            eyes(2, UnitChoice::Trooper, 1, &log, holds_fire),
        ],
        5,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(300.0, 95.0));
    land(
        &mut s,
        1,
        (1, 0, 0),
        0,
        Vec2::new(1.0, 1.0),
        Vec2::new(300.0, 95.0),
    );
    land(
        &mut s,
        31,
        (1, 0, 0),
        0,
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
