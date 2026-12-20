//! Scoring, firing closure, segment end and arena broadcasts in the segment
//! (WI 5553): ruleset v10 §9.2, §9.3, §9.5 and §9.6, ref-9 §2 and §4.9, and
//! Astra's S5 to S21. Hits come from synthetic lobs put in the air by
//! units that really carry the emitters named (E5), so every hit is valid
//! and attributable without an accuracy roll; beam fouls come from real
//! beams, which a teammate stops without a roll.

use super::combat_tests::{beam, index, run_to};
use super::tests::{duel_rules, hit};
use super::*;
use crate::field::{Gate, Inward};
use crate::metrics::{AimRecord, UnitTally};
use crate::reference::{minimum_armed, minimum_unit};
use crate::scoring::{ratio, whole, Share};
use crate::sensing::{Broadcast, TeamLabel};
use crate::unit::UnitChoice;
use num_traits::Zero;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

type Plan = fn(usize, &View) -> Vec<FireRequest>;

/// What one controller had on one call: tick, gate, roster index, its
/// request results and its team's broadcasts.
#[derive(Clone, Debug)]
struct Call {
    tick: u32,
    gate: u32,
    k: usize,
    results: Vec<FireResult>,
    broadcasts: Vec<Broadcast>,
}
type Calls = Rc<RefCell<Vec<Call>>>;

struct Stander {
    gate: u32,
    k: usize,
    plan: Plan,
    log: Calls,
}
impl Controller for Stander {
    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        self.log.borrow_mut().push(Call {
            tick: view.tick,
            gate: self.gate,
            k: self.k,
            results: view.results.to_vec(),
            broadcasts: view.picture.broadcasts.clone(),
        });
        MoveCommand::default()
    }
    fn fire(&mut self, view: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        (self.plan)(self.k, view)
    }
}
struct Standers(u32, Plan, Calls);
impl TeamProgram for Standers {
    fn name(&self) -> &str {
        "standers"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        let k = setup.roster_index;
        Box::new(Stander {
            gate: self.0,
            k,
            plan: self.1,
            log: self.2.clone(),
        })
    }
}

fn holds(_: usize, _: &View) -> Vec<FireRequest> {
    Vec::new()
}

fn side(gate: u32, groups: Vec<(usize, UnitChoice)>, plan: Plan, log: &Calls) -> TeamEntry {
    TeamEntry {
        entrant: 100 + u64::from(gate),
        gate,
        roster: Roster::from_groups(format!("gate {gate}"), groups),
        program: Box::new(Standers(gate, plan, log.clone())),
    }
}

/// Two light mortars on one L hull, emitters 0 and 1.
fn twin_mortar() -> UnitChoice {
    use crate::catalogue::{Chassis, ComponentId::*};
    use crate::unit::{CustomDesign, Part};
    UnitChoice::Custom(CustomDesign::new(
        "Twin mortar",
        Chassis::L,
        vec![Part::new(D1), Part::new(P2), Part::new(L1), Part::new(L1)],
    ))
}

/// 1000 × 600, three gates of three pads: gate 1 at (115, 95), (115, 125),
/// (115, 155); gate 2 at (915, 95) and down; gate 3 at (915, 415) and down.
/// Not a valid field.
fn arena() -> Field {
    let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
    Field {
        name: "arena".into(),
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

fn spec(s: &Segment, gate: u32, k: usize) -> UnitSpec {
    s.teams
        .iter()
        .find(|t| t.id.0 == gate)
        .expect("a team")
        .roster
        .units[k]
        .clone()
}

/// A lob from `(gate, k, emitter)` launched on `launch`, landing on
/// `lands_on` at `at` with the emitter's real power and blast.
fn lob_at(s: &mut Segment, lands_on: u32, firer: (u32, usize, usize), launch: u32, at: Vec2) {
    let Emitter::Lob(_, l) = spec(s, firer.0, firer.1).emitters[firer.2] else {
        panic!("not a lob emitter");
    };
    s.in_flight.push(LobShot {
        tick: launch,
        lands_on,
        gate: firer.0,
        roster_index: firer.1,
        emitter: firer.2,
        from: Vec2::new(500.0, 590.0),
        aim: at,
        launch_distance: 300.0,
        impact: at,
        power: l.power,
        blast_radius: l.blast_radius,
    });
    s.in_flight.sort_by_key(LobShot::key);
}

/// Enough lobs from `(gate, k)` landing together on `lands_on` at `at` to
/// remove `ip`: alternate emitters, distinct launch ticks.
fn volley(s: &mut Segment, lands_on: u32, firer: (u32, usize), at: Vec2, ip: u32) {
    let Emitter::Lob(_, l) = spec(s, firer.0, firer.1).emitters[0] else {
        panic!("not a lob emitter");
    };
    let n = ip.div_ceil(l.power);
    for i in 0..n {
        lob_at(s, lands_on, (firer.0, firer.1, (i % 2) as usize), i, at);
    }
}

fn score(s: &Segment, gate: u32) -> TeamScore {
    s.scores()
        .into_iter()
        .find(|x| x.gate == gate)
        .expect("a team")
}

/// F1: the scoring record's signed totals reproduce every team's `H`, `F`
/// and `Q` exactly, and no value went unpaid.
fn assert_record_reproduces_scores(s: &Segment) {
    let record = s.scoring_record();
    for score in s.scores() {
        assert_eq!(
            record.totals(score.gate),
            (score.gross(), score.friendly.clone(), score.fouls.clone()),
            "gate {}",
            score.gate
        );
    }
    assert!(record.unpaid.is_zero());
}

/// F2: every roster position has a line, and each team's unit lines add up
/// to its team counts.
fn assert_units_reconcile(s: &Segment) {
    let m = s.metrics();
    for t in s.teams() {
        let lines: Vec<&UnitTally> = (0..t.roster_units)
            .map(|k| {
                m.units
                    .get(&(t.gate, k))
                    .expect("a line for every position")
            })
            .collect();
        let team = &m.teams[&t.gate];
        let sum = |f: fn(&UnitTally) -> u64| lines.iter().map(|u| f(u)).sum::<u64>();
        assert_eq!(sum(|u| u.requests), team.requests);
        let mut refusals: BTreeMap<Refusal, u64> = BTreeMap::new();
        for u in &lines {
            for (r, n) in &u.refusals {
                *refusals.entry(*r).or_insert(0) += n;
            }
        }
        assert_eq!(refusals, team.refusals);
        assert_eq!(sum(|u| u.beams.valid), team.beams.valid);
        assert_eq!(sum(|u| u.beams.invalid), team.beams.invalid);
        assert_eq!(sum(|u| u.beams.foul), team.beams.foul);
        assert_eq!(sum(|u| u.beams.miss), team.beams.miss);
        assert_eq!(sum(|u| u.beams.blocked()), team.beams.blocked());
        assert_eq!(sum(|u| u.beams.edge), team.beams.edge);
        assert_eq!(sum(|u| u.beams.expired), team.beams.expired);
        assert_eq!(sum(|u| u.lobs_launched), team.lobs_launched);
        assert_eq!(sum(|u| u.lob_valid_hits), team.lob_valid_hits);
        assert_eq!(sum(|u| u.lob_invalid_hits), team.lob_invalid_hits);
        assert_eq!(sum(|u| u.hostile_hits), team.hostile_hits);
        assert_eq!(sum(|u| u.friendly_hits), team.friendly_hits);
        assert_eq!(sum(|u| u.hits_received), team.hits_received);
        let ip = lines.iter().fold(Credit::zero(), |a, u| a + &u.ip_removed);
        assert_eq!(ip, team.ip_removed);
        let credit = lines.iter().fold(Credit::zero(), |a, u| {
            a + &u.credit.hostile - &u.credit.friendly - &u.credit.fouls
        });
        let by_weapon = team.by_weapon.values().fold(Credit::zero(), |a, c| {
            a + &c.hostile - &c.friendly - &c.fouls
        });
        assert_eq!(credit, by_weapon);
    }
}

fn pos(s: &Segment, gate: u32, k: usize) -> Vec2 {
    s.units()
        .into_iter()
        .find(|u| u.gate == gate && u.roster_index == k)
        .expect("deployed")
        .pos
}

// ---------------------------------------------------------- S5, S6, S21 ----

/// S21: "Three teams contributing to one target, including its own team,
/// with simultaneous overkill." Gate 1's Trooper (V = 137, 6 IP) loses 2
/// to gate 2 on tick 5. On tick 6 gates 1, 2 and 3 each land 2 on its last
/// 4 (`P = 6`, so each `q = 2 × 4 / 6 = 4/3`), and it is stunned. Ruleset
/// v10 §9.2: each hit earns `0.4 × R₀ × q / I₀`; the stun pays `0.1 × R₀`
/// by IP removed in the life; "A share belonging to the target's own team
/// is a deduction". Gate 2 removed 10/3: hits 274/9, stun 137/18. Gate 3
/// and gate 1 each removed 4/3: 137/9 apiece, gate 1's as `F`. Half the
/// value is left. The result is the same whatever the order of entries
/// and units.
#[test]
fn three_teams_and_the_targets_own_share_one_overkill() {
    let mut first: Option<(Vec<TeamScore>, u64)> = None;
    for (reverse_entries, reverse_units) in [(false, false), (true, false), (false, true)] {
        let log = Calls::default();
        let mut entries = vec![
            side(
                1,
                vec![(1, UnitChoice::Trooper), (1, twin_mortar())],
                holds,
                &log,
            ),
            side(2, vec![(1, twin_mortar())], holds, &log),
            side(3, vec![(1, twin_mortar())], holds, &log),
        ];
        if reverse_entries {
            entries.reverse();
        }
        let mut s = Segment::new_unvalidated(duel_rules(), arena(), entries, 4).unwrap();
        run_to(&mut s, 0);
        let target = Vec2::new(500.0, 300.0);
        place(&mut s, 1, 0, target);
        let t = spec(&s, 1, 0);
        assert_eq!((t.price, t.ip), (137, 6));
        lob_at(&mut s, 5, (2, 0, 0), 1, target);
        lob_at(&mut s, 6, (3, 0, 0), 1, target);
        lob_at(&mut s, 6, (1, 1, 0), 1, target);
        lob_at(&mut s, 6, (2, 0, 1), 1, target);
        while s.tick() <= 6 {
            if reverse_units {
                s.units.reverse();
            }
            s.step();
        }
        assert_eq!(
            s.events().last().map(|e| (e.tick, e.change)),
            Some((6, Change::Stunned))
        );
        let g2 = score(&s, 2);
        assert_eq!(g2.hostile[&Share::Hit], ratio(274, 9));
        assert_eq!(g2.hostile[&Share::Stun], ratio(137, 18));
        assert_eq!(g2.gross(), ratio(685, 18));
        assert_eq!(score(&s, 3).gross(), ratio(137, 9));
        let g1 = score(&s, 1);
        assert_eq!(
            (g1.gross(), g1.friendly.clone()),
            (Credit::zero(), ratio(137, 9))
        );
        assert_eq!(g1.raw(), ratio(-137, 9));
        let i = index(&s, 1, 0);
        assert_eq!(*s.units[i].ledger.unawarded(), ratio(137, 2));
        // Metrics: tags, friendly hits, the stun's cause.
        let m = s.metrics();
        assert_eq!(m.teams[&2].tags_inflicted, Some((5, 6)));
        assert_eq!(m.teams[&1].tags_received, Some((5, 6)));
        assert_eq!(m.teams[&1].friendly_hits, 1);
        assert_eq!(m.teams[&1].tags_inflicted, None, "a friendly hit is no tag");
        assert_eq!(m.teams[&2].ip_removed, ratio(10, 3));
        let stun = &m.stuns[0];
        assert_eq!(
            (stun.tick, stun.cause(), stun.friendly),
            (6, Some("lob"), true)
        );
        assert_eq!(m.last_score_change, Some(6));
        // F1: the record keeps each shot's share against the Trooper.
        let target = (1, 0);
        let c = &s.scoring_record().contributions[&(
            Source {
                gate: 1,
                roster_index: 1,
                emitter: 0,
                launch_tick: 1,
                weapon: Weapon::Lob,
            },
            target,
        )];
        assert_eq!(c.removed, ratio(4, 3));
        assert_eq!(c.total(), ratio(137, 9));
        assert_record_reproduces_scores(&s);
        assert_units_reconcile(&s);
        assert_eq!(m.units[&(2, 0)].ip_removed, ratio(10, 3));
        assert_eq!(m.units[&(1, 0)].tags_received, Some((5, 6)));
        let got = (s.scores(), s.state_hash());
        match &first {
            None => first = Some(got),
            Some(f) => assert_eq!(&got, f, "{reverse_entries} {reverse_units}"),
        }
    }
}

/// S6's regression in the segment: gate 2 removes all six IP of gate 1's
/// Trooper (V = 137) on tick 5, it reboots with 3 on 155, and gate 3
/// removes those three on 160 with no reboot left. Gate 2: 68.5 for the
/// first life plus 137/6 of the cumulative half (6 of 9 IP); gate 3: 0.4
/// × 68.5 = 27.4 for hits, half of the remaining 41.1 for finishing, and
/// 3/9 of the other half. Together exactly 137.
#[test]
fn s6_a_disabled_unit_pays_exactly_its_price() {
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            side(1, vec![(2, UnitChoice::Trooper)], holds, &log),
            side(2, vec![(1, twin_mortar())], holds, &log),
            side(3, vec![(1, twin_mortar())], holds, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    let target = Vec2::new(500.0, 300.0);
    place(&mut s, 1, 0, target);
    volley(&mut s, 5, (2, 0), target, 6);
    volley(&mut s, 160, (3, 0), target, 3);
    run_to(&mut s, 160);
    assert_eq!(
        s.events().last().map(|e| (e.tick, e.change)),
        Some((160, Change::Disabled { from_active: true }))
    );
    let half = ratio(411, 20); // D / 2, D = 68.5 − 27.4 = 41.1
    let g2 = score(&s, 2).gross();
    let g3 = score(&s, 3).gross();
    assert_eq!(g2.clone(), ratio(137, 2) + &half * ratio(2, 3));
    assert_eq!(g3.clone(), ratio(137, 5) + &half + &half * ratio(1, 3));
    assert_eq!(g2 + g3, whole(137));
    let i = index(&s, 1, 0);
    assert!(s.units[i].ledger.unawarded().is_zero());
    // The stun ended in a reboot; the second life ended without one.
    let m = s.metrics();
    assert_eq!(m.stuns.len(), 1);
    assert_eq!(m.stuns[0].end, Some(StunEnd::Rebooted(155)));
    assert_eq!(m.reboot_rates(), (Some((1, 1)), Some((1, 1))));
}

// ------------------------------------------------------------------ S7 ----

/// S21: "Two beam fouls and a real hit on the same target in one tick.
/// Reverse the shooters' storage." Gate 1's two minimum armed units at
/// (250, 300) and (300, 250) fire their B1s (power `p`) east and down into
/// their teammate, a Trooper at (300, 300), on tick 5, while gate 2's lob
/// lands on it for 2. Ruleset v10 §9.2 [council]: each foul separately, on
/// a copy of the teammate before combat, one hypothetical friendly lob of
/// the beam's power "excluding every other hit and foul": `0.4 × 137 × p /
/// 6`, deducted 1.5 times, so `137p/10` a foul. The real hit pays gate 2 274/15 as if the fouls had not
/// happened. Without the lob (S7's trap: a target with only fouls) the
/// deductions are the same.
#[test]
fn two_fouls_and_a_real_hit_on_one_target() {
    fn fire(k: usize, v: &View) -> Vec<FireRequest> {
        match (v.tick, k) {
            (5, 0) => vec![beam(0, 0.0)],
            (5, 1) => vec![beam(0, -PI / 2.0)],
            _ => Vec::new(),
        }
    }
    let mut first = None;
    for with_lob in [true, false] {
        for reverse in [false, true] {
            let log = Calls::default();
            let mut s = Segment::new_unvalidated(
                duel_rules(),
                arena(),
                vec![
                    side(
                        1,
                        vec![(2, minimum_armed()), (1, UnitChoice::Trooper)],
                        fire,
                        &log,
                    ),
                    side(2, vec![(1, twin_mortar())], holds, &log),
                ],
                4,
            )
            .unwrap();
            run_to(&mut s, 0);
            let target = Vec2::new(300.0, 300.0);
            place(&mut s, 1, 0, Vec2::new(250.0, 300.0));
            place(&mut s, 1, 1, Vec2::new(300.0, 250.0));
            place(&mut s, 1, 2, target);
            if with_lob {
                lob_at(&mut s, 5, (2, 0, 0), 1, target);
            }
            while s.tick() <= 5 {
                if reverse {
                    s.units.reverse();
                }
                s.step();
            }
            assert!(s.shots().iter().all(|x| matches!(
                x.outcome,
                BeamOutcome::Foul {
                    roster_index: 2,
                    ..
                }
            )));
            assert_eq!(s.shots().len(), 2);
            let Emitter::Beam(_, b1) = spec(&s, 1, 0).emitters[0] else {
                panic!("a beam");
            };
            let p = i64::from(b1.power);
            let g1 = score(&s, 1);
            assert_eq!(g1.fouls, ratio(137 * p, 5));
            assert!(g1.friendly.is_zero() && g1.gross().is_zero());
            let ip = s
                .units()
                .into_iter()
                .find(|u| u.gate == 1 && u.roster_index == 2)
                .unwrap()
                .ip;
            if with_lob {
                assert_eq!(score(&s, 2).gross(), ratio(274, 15));
                assert_eq!(ip, 4);
            } else {
                assert!(score(&s, 2).gross().is_zero());
                assert_eq!(ip, 6, "a foul changes nothing about the target");
            }
            assert_eq!(s.metrics().teams[&1].beams.foul, 2);
            // F1: each offending beam's own deduction.
            let fouls: Vec<Credit> = s.scoring_record().fouls.values().cloned().collect();
            assert_eq!(fouls, vec![ratio(137 * p, 10); 2]);
            assert!(s
                .scoring_record()
                .fouls
                .keys()
                .all(|(_, target)| *target == (1, 2)));
            assert_record_reproduces_scores(&s);
            assert_units_reconcile(&s);
            assert_eq!(s.metrics().units[&(1, 0)].beams.foul, 1);
            assert_eq!(s.metrics().units[&(1, 1)].beams.foul, 1);
            assert_eq!(
                s.metrics().teams[&1].by_weapon[&Weapon::Beam].fouls,
                ratio(137 * p, 5)
            );
            let got = (with_lob, s.scores(), s.state_hash());
            if reverse {
                assert_eq!(Some(&got), first.as_ref());
            }
            first = Some(got);
        }
    }
}

// ------------------------------------------------------- S10, S11 ----

/// Gates 1 and 2 with one twin mortar each, standing on their first pads.
fn mortars(plan1: Plan, log: &Calls, ticks: u32) -> Segment {
    let mut rules = duel_rules();
    rules.params.segment_ticks = ticks;
    let mut s = Segment::new_unvalidated(
        rules,
        arena(),
        vec![
            side(1, vec![(1, twin_mortar())], plan1, log),
            side(2, vec![(1, twin_mortar())], holds, log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    s
}

/// Stuns gate `target`'s mortar on 5 from `by`, and finishes it on 65, the
/// first tick after its grace.
fn stun_and_finish(s: &mut Segment, target: u32, by: u32) {
    let at = pos(s, target, 0);
    let ip = spec(s, target, 0).ip;
    assert_eq!(spec(s, target, 0).stun_grace_ticks, 60);
    volley(s, 5, (by, 0), at, ip);
    lob_at(s, 65, (by, 0, 0), 30, at);
}

/// S11: "Last opponent disabled [...] Bonus applies"; "Last active
/// opponent becomes stunned with a reboot: Still two contenders". Ruleset
/// v10 §9.6 [council]: firing closes in step 7 of tick 65 and, with no lob
/// in flight, the segment ends after it: `tick()` is 66 (S11). Gate 1 has
/// earned gate 2's whole price `V`, 0.5 V before the elimination tick and
/// 0.5 V on it, and the bonus is `min(1000, 2V)`.
#[test]
fn the_last_opponent_disabled_ends_the_segment_with_the_bonus() {
    let log = Calls::default();
    let mut s = mortars(holds, &log, 6000);
    let v = whole(i64::from(spec(&s, 2, 0).price));
    stun_and_finish(&mut s, 2, 1);
    run_to(&mut s, 5);
    assert_eq!(s.contenders(), vec![1, 2], "a stunned unit with a reboot");
    assert_eq!(s.firing_closed(), None);
    while !s.finished() {
        s.step();
    }
    assert_eq!(s.tick(), 66);
    assert_eq!(s.firing_closed(), Some(65));
    let bonus = (whole(2) * &v).min(whole(1000));
    let ending = s.ending().unwrap();
    assert_eq!(
        ending,
        &Ending {
            reason: EndReason::FiringClosed,
            last_tick: 65,
            tick_limit: 6000,
            contenders: vec![1],
            bonus: Some((1, bonus.clone())),
        }
    );
    let g1 = score(&s, 1);
    assert_eq!(g1.gross(), v);
    assert_eq!(g1.raw(), &v + &bonus);
    let m = s.metrics();
    assert_eq!(m.first_elimination, Some(65));
    assert_eq!(m.teams[&2].eliminated_on, Some(65));
    let half = &v / whole(2);
    assert_eq!(
        m.credit_at_first_elimination[&1],
        (half.clone(), half.clone())
    );
    assert_eq!(m.stuns[0].end, Some(StunEnd::Disabled(65)));
    assert_eq!(log.borrow().iter().map(|c| c.tick).max(), Some(65));
    // F1: the finishing hit on the stunned mortar removed no IP and has no
    // place in the cumulative history, but the record keeps its share.
    let finisher = Source {
        gate: 1,
        roster_index: 0,
        emitter: 0,
        launch_tick: 30,
        weapon: Weapon::Lob,
    };
    let c = &s.scoring_record().contributions[&(finisher, (2, 0))];
    assert!(c.removed.is_zero());
    assert_eq!(c.shares[&Share::Finish], &v / whole(4));
    assert_record_reproduces_scores(&s);
    assert_units_reconcile(&s);
}

/// Ruleset v10 §9.6 [council]: "Lobs in flight still resolve even when
/// their firing teams have been eliminated"; the segment ends once "no
/// lobs remain in flight". ref-9 §4.9 [council]: once firing has closed,
/// "every otherwise well-formed firing request is refused with
/// `FiringClosed`, before the protection, readiness, aim-legality and
/// energy checks. This refusal incurs no controller fault, spends no
/// energy and leaves readiness unchanged." Gate 1's spare lob lands on
/// open ground on 80, so play goes on to 80. On 70 gate 1 asks to fire both
/// emitters and a third that does not exist: the malformed one is still a
/// fault, the others are refused for closure.
#[test]
fn closure_refuses_new_shots_and_waits_for_lobs_in_flight() {
    fn on_70(_: usize, v: &View) -> Vec<FireRequest> {
        if v.tick != 70 {
            return Vec::new();
        }
        let at = Aim::Point(Vec2::new(500.0, 100.0));
        vec![
            FireRequest {
                emitter: 0,
                aim: at,
                target: None,
            },
            FireRequest {
                emitter: 9,
                aim: at,
                target: None,
            },
            FireRequest {
                emitter: 1,
                aim: at,
                target: None,
            },
        ]
    }
    let log = Calls::default();
    let mut s = mortars(on_70, &log, 6000);
    stun_and_finish(&mut s, 2, 1);
    lob_at(&mut s, 80, (1, 0, 1), 40, Vec2::new(500.0, 500.0));
    while !s.finished() {
        s.step();
    }
    assert_eq!((s.firing_closed(), s.tick()), (Some(65), 81));
    assert_eq!(s.ending().unwrap().reason, EndReason::FiringClosed);
    assert_eq!(s.ending().unwrap().last_tick, 80);
    let results = log
        .borrow()
        .iter()
        .find(|c| c.gate == 1 && c.tick == 71)
        .unwrap()
        .results
        .clone();
    assert_eq!(
        results,
        vec![
            FireResult::Refused(Refusal::FiringClosed),
            FireResult::Refused(Refusal::NoSuchEmitter),
            FireResult::Refused(Refusal::FiringClosed),
        ]
    );
    let me = s.units().into_iter().find(|u| u.gate == 1).unwrap();
    assert_eq!(me.command_faults, 1);
    assert!(s.lobs().is_empty(), "no shot launched after closure");
    assert_eq!(s.metrics().teams[&1].refusals[&Refusal::FiringClosed], 2);
    assert_eq!(
        s.metrics().units[&(1, 0)].refusals[&Refusal::FiringClosed],
        2
    );
    // F8: "This refusal [...] spends no energy and leaves readiness
    // unchanged": the same as a twin that asked for nothing.
    let mut quiet = mortars(holds, &log, 6000);
    stun_and_finish(&mut quiet, 2, 1);
    lob_at(&mut quiet, 80, (1, 0, 1), 40, Vec2::new(500.0, 500.0));
    while !quiet.finished() {
        quiet.step();
    }
    let (a, b) = (index(&s, 1, 0), index(&quiet, 1, 0));
    assert_eq!(s.units[a].body.energy, quiet.units[b].body.energy);
    assert_eq!(s.units[a].ready_on, quiet.units[b].ready_on);
}

/// F8 (checkpoint 2 review): an elimination on the final tick and a lob
/// due exactly on tick `N`. A 66-tick segment: gate 2's mortar is finished
/// on 65, the last tick, so the segment ends at its limit with gate 1 alone
/// in contention and paid the bonus; gate 1's own lob due on 66 = `N`
/// never lands, while one due on 65 does. G1 of the checkpoint 3 review and
/// ruleset v10 §9.6 [council]: "Record the termination reason as
/// `TickLimit` whenever the final tick played is the configured last tick,
/// including when firing is also closed and no lobs remain in flight." So
/// the fixture runs with and without the lob due on `N`: without it both
/// conditions hold, and the reason, closure tick, contenders and bonus are
/// the same.
#[test]
fn an_elimination_on_the_last_tick_and_a_lob_due_on_tick_n() {
    let mut endings = Vec::new();
    for due_on_n in [true, false] {
        let log = Calls::default();
        let mut s = mortars(holds, &log, 66);
        stun_and_finish(&mut s, 2, 1);
        let me = pos(&s, 1, 0);
        if due_on_n {
            lob_at(&mut s, 66, (1, 0, 1), 41, me);
        }
        lob_at(&mut s, 65, (1, 0, 1), 40, Vec2::new(500.0, 500.0));
        let put = s.in_flight().len() as u64;
        while !s.finished() {
            s.step();
        }
        assert_eq!(s.tick(), 66);
        assert_eq!(s.firing_closed(), Some(65));
        let ending = s.ending().unwrap();
        assert_eq!(
            (ending.reason, ending.last_tick, ending.tick_limit),
            (EndReason::TickLimit, 65, 66)
        );
        assert_eq!(ending.contenders, vec![1]);
        assert_eq!(ending.bonus.as_ref().map(|b| b.0), Some(1));
        assert_eq!(s.metrics().teams[&2].eliminated_on, Some(65));
        let unresolved = usize::from(due_on_n);
        assert_eq!(s.in_flight().len(), unresolved);
        if due_on_n {
            assert_eq!(s.in_flight()[0].lands_on, 66);
        }
        assert_eq!(
            s.metrics().teams[&1].lobs_landed,
            put - unresolved as u64,
            "all but the one due on N"
        );
        assert!(score(&s, 1).friendly.is_zero());
        endings.push(ending.clone());
    }
    assert_eq!(endings[0], endings[1]);
}

/// S11: "Lob due on tick 6000: No impact or credit." Ruleset v10 §9.6: "At
/// the tick limit, lobs still in flight remain recorded as unresolved. They
/// produce no subsequent impact, award or report. No additional tick is
/// played." A 75-tick segment: firing closes on 65 with a lob due on 80.
/// The segment ends at the limit, the lob unresolved, and gate 1 alone in
/// contention takes the bonus.
#[test]
fn a_lob_due_after_the_limit_never_lands() {
    let log = Calls::default();
    let mut s = mortars(holds, &log, 75);
    stun_and_finish(&mut s, 2, 1);
    let me = pos(&s, 1, 0);
    lob_at(&mut s, 80, (1, 0, 1), 40, me);
    while !s.finished() {
        s.step();
    }
    assert_eq!(s.tick(), 75);
    let ending = s.ending().unwrap();
    assert_eq!(
        (ending.reason, ending.last_tick),
        (EndReason::TickLimit, 74)
    );
    assert_eq!(s.in_flight().len(), 1);
    assert!(score(&s, 1).friendly.is_zero());
    assert_eq!(ending.bonus.as_ref().map(|b| b.0), Some(1));
}

/// S11: "Two teams simultaneously lose their last units, [...] End
/// immediately, no bonus" and S21: "Simultaneous elimination of the last
/// two contenders with a lob still in flight." Both mortars are stunned on
/// 5 and finished on 65; a lob still in the air lands on 90 and play goes
/// on to it with nobody in contention. "If the last impacts eliminate every
/// team, no bonus is paid."
#[test]
fn simultaneous_elimination_pays_no_bonus() {
    for spare in [false, true] {
        let log = Calls::default();
        let mut s = mortars(holds, &log, 6000);
        stun_and_finish(&mut s, 2, 1);
        stun_and_finish(&mut s, 1, 2);
        if spare {
            lob_at(&mut s, 90, (2, 0, 1), 40, Vec2::new(500.0, 500.0));
        }
        while !s.finished() {
            s.step();
        }
        assert_eq!(s.firing_closed(), Some(65));
        let ending = s.ending().unwrap();
        assert_eq!(ending.last_tick, if spare { 90 } else { 65 });
        assert!(ending.contenders.is_empty());
        assert_eq!(ending.bonus, None);
        assert!(score(&s, 1).bonus.is_zero() && score(&s, 2).bonus.is_zero());
        assert_eq!(score(&s, 1).gross(), score(&s, 2).gross());
    }
}

/// S11: "Eliminated team's lob disables the provisional survivor: No bonus
/// if nobody remains"; "Closure and bonus eligibility must be separate
/// decisions." Both mortars are stunned on 5; gate 1 finishes gate 2's on
/// 65 and firing closes with gate 1 alone in contention, but gate 2's lob
/// already in the air finishes gate 1's on 70.
#[test]
fn an_eliminated_teams_lob_can_deny_the_bonus() {
    let log = Calls::default();
    let mut s = mortars(holds, &log, 6000);
    stun_and_finish(&mut s, 2, 1);
    let me = pos(&s, 1, 0);
    let ip = spec(&s, 1, 0).ip;
    volley(&mut s, 5, (2, 0), me, ip);
    lob_at(&mut s, 70, (2, 0, 0), 40, me);
    while !s.finished() {
        s.step();
    }
    assert_eq!(s.firing_closed(), Some(65));
    let ending = s.ending().unwrap();
    assert_eq!((ending.last_tick, ending.bonus.clone()), (70, None));
    assert!(ending.contenders.is_empty());
    // Gate 2's finishing share was earned after its elimination (§9.2:
    // "It includes shares earned after the firing unit or its team has
    // been eliminated").
    assert_eq!(score(&s, 2).gross(), score(&s, 1).gross());
}

/// S11: "Sole survivor is stunned with a reboot: Qualifies." ruleset v10
/// §9.6: "A team represented solely by a stunned unit awaiting reboot
/// qualifies." On 65 gate 1 finishes gate 2's mortar while gate 2's volley
/// stuns gate 1's.
#[test]
fn a_stunned_survivor_with_a_reboot_takes_the_bonus() {
    let log = Calls::default();
    let mut s = mortars(holds, &log, 6000);
    stun_and_finish(&mut s, 2, 1);
    let me = pos(&s, 1, 0);
    let ip = spec(&s, 1, 0).ip;
    volley(&mut s, 65, (2, 0), me, ip);
    while !s.finished() {
        s.step();
    }
    let ending = s.ending().unwrap();
    assert_eq!((ending.last_tick, ending.contenders.clone()), (65, vec![1]));
    let g1 = score(&s, 1);
    assert_eq!(
        ending.bonus,
        Some((1, (whole(2) * g1.gross()).min(whole(1000))))
    );
    assert!(matches!(
        s.units().into_iter().find(|u| u.gate == 1).unwrap().life,
        Life::Stunned { since: 65 }
    ));
}

/// S11: "Two unarmed teams remain: Play to limit, no bonus". Two teams of
/// genuinely unarmed units (F8) contend to the limit.
#[test]
fn two_contenders_at_the_limit_share_no_bonus() {
    let log = Calls::default();
    let mut rules = duel_rules();
    rules.params.segment_ticks = 30;
    let mut s = Segment::new_unvalidated(
        rules,
        arena(),
        vec![
            side(1, vec![(2, minimum_unit())], holds, &log),
            side(2, vec![(1, minimum_unit())], holds, &log),
        ],
        4,
    )
    .unwrap();
    assert!(s
        .teams
        .iter()
        .all(|t| t.roster.units.iter().all(|u| u.emitters.is_empty())));
    while !s.finished() {
        s.step();
    }
    let ending = s.ending().unwrap();
    assert_eq!(
        (ending.reason, ending.last_tick, ending.contenders.clone()),
        (EndReason::TickLimit, 29, vec![1, 2])
    );
    assert_eq!(ending.bonus, None);
    assert_eq!(s.firing_closed(), None);
    assert_eq!(s.metrics().last_score_change, None);
    assert!(s.scores().iter().all(|x| x.raw().is_zero()));
    assert_units_reconcile(&s);
}

// --------------------------------------------------- S13, S14, S15 ----

/// Rules with a 40-tick segment whose broadcasts fall on 10 and 20 (every
/// 10 before `Q = 30`) and then on 30.
fn broadcast_rules() -> Rules {
    let mut rules = duel_rules();
    rules.params.segment_ticks = 40;
    rules.params.broadcast_early_period = 10;
    rules
}

/// Ruleset v10 §9.3 [council]: "A scheduled broadcast is constructed and
/// delivered in step 2 of its stated tick [...] before any coach or
/// controller runs. It is delivered to every participating team's picture,
/// including its own occupancy and including teams with no active units."
/// "v10 [Ken for stunned units; council for the rest]: For each team having
/// at least one active or stunned unit, list the distinct grid cells
/// containing the centres of its active and stunned units." ref-9 §2: `column = min(3, floor(4x/W))`, `row = min(3,
/// floor(4y/H))`, row-major. Gate 1 sees nobody: its two units share
/// cell (0, 0); gate 2's unit, moved to (915, 500), is in (3, 3); gate 3's
/// are in (2, 3) and, moved to the bottom-right corner, (3, 3). Labels:
/// "assign new labels in lexicographic order of their complete ordered
/// lists of occupied cells", so to gate 1 gate 3 is 1 and gate 2 is 2,
/// against the order of their gate numbers. Gate 2's only unit is stunned
/// on 15: it still appears on 20 ("Stunned units count as well as active
/// ones").
#[test]
fn broadcasts_are_made_and_labelled_from_disclosed_cells() {
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        broadcast_rules(),
        arena(),
        vec![
            side(1, vec![(2, UnitChoice::Trooper)], holds, &log),
            side(2, vec![(1, UnitChoice::Trooper)], holds, &log),
            side(3, vec![(2, UnitChoice::Trooper)], holds, &log),
        ],
        4,
    )
    .unwrap();
    s.script_hits([hit(15, 2, 0, 6)]);
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(915.0, 500.0));
    place(&mut s, 3, 1, Vec2::new(1000.0, 600.0));
    run_to(&mut s, 20);
    let cell = |row, column| BroadcastCell { row, column };
    let p1 = s.picture(1).unwrap();
    assert!(p1.contacts.is_empty(), "a broadcast allocates no contact");
    assert_eq!(
        p1.broadcasts,
        vec![
            Broadcast {
                tick: 10,
                teams: vec![
                    (TeamLabel(0), vec![cell(0, 0)]),
                    (TeamLabel(1), vec![cell(2, 3), cell(3, 3)]),
                    (TeamLabel(2), vec![cell(3, 3)]),
                ],
            },
            Broadcast {
                tick: 20,
                teams: vec![
                    (TeamLabel(0), vec![cell(0, 0)]),
                    (TeamLabel(1), vec![cell(2, 3), cell(3, 3)]),
                    (TeamLabel(2), vec![cell(3, 3)]),
                ],
            },
        ]
    );
    // Gate 2, with no active unit, still receives the broadcast, and its
    // own stunned unit is in it.
    let p2 = s.picture(2).unwrap();
    assert_eq!(p2.broadcasts.len(), 2);
    assert_eq!(p2.broadcasts[1].teams.len(), 3);
    assert_eq!(p2.broadcasts[1].teams[0], (TeamLabel(0), vec![cell(3, 3)]));
    // Delivered before the controllers run on tick 10.
    let call = log
        .borrow()
        .iter()
        .find(|c| c.gate == 1 && c.tick == 10 && c.k == 0)
        .cloned()
        .unwrap();
    assert_eq!(call.broadcasts.last().map(|b| b.tick), Some(10));
    let before = log
        .borrow()
        .iter()
        .find(|c| c.gate == 1 && c.tick == 9)
        .cloned()
        .unwrap();
    assert!(before.broadcasts.is_empty());
    assert_eq!(s.teams().iter().map(|t| t.broadcasts).sum::<usize>(), 6);
}

/// Ken's ruling (ruleset v10 §9.3): "Stunned units are included whether or
/// not they are still in grace and whether or not a reboot is scheduled. A
/// cell occupied by several units of one team appears once for that team.
/// Omit teams with no active or stunned units. Waiting and disabled units
/// contribute no cells." A 120-tick segment broadcasting every 10 ticks to
/// 80, then on 90. Gate 1's two Troopers share cell (0, 0) and one is
/// stunned on 15: one entry. Gate 3's only Trooper is stunned on 5 and out
/// of grace from 65: still listed on 70. Gate 2's only Trooper is stunned on
/// 5 and disabled on 66: listed until 60 and omitted from 70, while it
/// still receives every broadcast. Each team's own entry is its label 0.
#[test]
fn stunned_units_count_in_broadcasts_and_disabled_ones_do_not() {
    let log = Calls::default();
    let mut rules = duel_rules();
    rules.params.segment_ticks = 120;
    rules.params.broadcast_early_period = 10;
    let mut s = Segment::new_unvalidated(
        rules,
        arena(),
        vec![
            side(1, vec![(2, UnitChoice::Trooper)], holds, &log),
            side(2, vec![(1, UnitChoice::Trooper)], holds, &log),
            side(3, vec![(1, UnitChoice::Trooper)], holds, &log),
        ],
        4,
    )
    .unwrap();
    s.script_hits([
        hit(15, 1, 0, 6),
        hit(5, 2, 0, 6),
        hit(66, 2, 0, 1),
        hit(5, 3, 0, 6),
    ]);
    run_to(&mut s, 90);
    let own = |gate: u32, tick: u32| -> Option<Vec<BroadcastCell>> {
        s.picture(gate)
            .unwrap()
            .broadcasts
            .iter()
            .find(|b| b.tick == tick)
            .expect("broadcast received")
            .teams
            .iter()
            .find(|(l, _)| *l == TeamLabel(0))
            .map(|(_, c)| c.clone())
    };
    let cell = |row, column| BroadcastCell { row, column };
    assert_eq!(
        own(1, 20),
        Some(vec![cell(0, 0)]),
        "active and stunned, once"
    );
    assert!(matches!(
        s.units()
            .into_iter()
            .find(|u| u.gate == 1 && u.roster_index == 0)
            .unwrap()
            .life,
        Life::Stunned { since: 15 }
    ));
    for t in [10, 60] {
        assert_eq!(own(2, t), Some(vec![cell(0, 3)]), "stunned in grace, {t}");
    }
    assert_eq!(own(3, 70), Some(vec![cell(2, 3)]), "stunned after grace");
    assert_eq!(own(2, 70), None, "disabled");
    assert_eq!(own(2, 90), None);
    let p1 = s.picture(1).unwrap();
    let count = |t: u32| {
        p1.broadcasts
            .iter()
            .find(|b| b.tick == t)
            .unwrap()
            .teams
            .len()
    };
    assert_eq!((count(60), count(70), count(90)), (3, 2, 2));
    assert_eq!(s.picture(2).unwrap().broadcasts.len(), 9);
}

/// S15's test: "Two previously unknown teams occupying identical sets of
/// cells but having different numbers of units. Vary their true positions
/// within those cells without changing the disclosed sets. The label
/// assignment must not use those variations." Gates 2 and 3 each occupy
/// cells (1, 2) and (2, 2), gate 2 with three units, gate 3 with two; the
/// positions vary between runs, and which team has its least-x unit first
/// is swapped. F8: the unit counts are exchanged too, gate 2 with two and
/// gate 3 with three. Gate 1's labels for them are the same in every run.
#[test]
fn identical_broadcast_cells_label_by_the_local_tie_break_alone() {
    let layouts: [[(f64, f64); 5]; 3] = [
        [
            (510.0, 160.0),
            (520.0, 310.0),
            (700.0, 200.0),
            (600.0, 170.0),
            (690.0, 400.0),
        ],
        [
            (740.0, 290.0),
            (505.0, 151.0),
            (730.0, 449.0),
            (502.0, 299.0),
            (600.0, 440.0),
        ],
        [
            (650.0, 250.0),
            (651.0, 350.0),
            (700.0, 260.0),
            (501.0, 160.0),
            (502.0, 440.0),
        ],
    ];
    let mut first: Option<(BTreeMap<TeamId, TeamLabel>, Vec<Broadcast>)> = None;
    for (layout, big) in layouts.into_iter().flat_map(|l| [(l, 2u32), (l, 3)]) {
        let small = 5 - big;
        let log = Calls::default();
        let mut s = Segment::new_unvalidated(
            broadcast_rules(),
            arena(),
            vec![
                side(1, vec![(1, UnitChoice::Trooper)], holds, &log),
                side(big, vec![(3, minimum_armed())], holds, &log),
                side(small, vec![(2, minimum_armed())], holds, &log),
            ],
            4,
        )
        .unwrap();
        run_to(&mut s, 0);
        // Out of every sensor: gate 1 faces east from (115, 95) with 160 m
        // of front sensor; gates 2 and 3 face west from beyond x = 500.
        for (n, &(x, y)) in layout.iter().enumerate() {
            let (gate, k) = if n < 3 { (big, n) } else { (small, n - 3) };
            place(&mut s, gate, k, Vec2::new(x, y));
        }
        run_to(&mut s, 10);
        let p1 = s.picture(1).unwrap();
        assert!(p1.contacts.is_empty() && p1.gates.is_empty());
        let cells = vec![
            BroadcastCell { row: 1, column: 2 },
            BroadcastCell { row: 2, column: 2 },
        ];
        let b = p1.broadcasts[0].clone();
        assert_eq!(b.teams[1].1, cells);
        assert_eq!(b.teams[2].1, cells);
        let labels = team_of(&s, 1).picture.labels().clone();
        assert_eq!(labels.len(), 3);
        match &first {
            None => first = Some((labels, vec![b])),
            Some(f) => assert_eq!((&labels, &vec![b]), (&f.0, &f.1)),
        }
    }
}

fn team_of(s: &Segment, gate: u32) -> &TeamRun {
    s.teams.iter().find(|t| t.id.0 == gate).expect("a team")
}

// ------------------------------------------------------- S16, S21 ----

/// Ruleset v10 §9.5 [council]: "First contact is the first ordinary
/// observation of an enemy unit. Record it by observing unit, by observing
/// team and for the segment." S16: "Recording only the identity of the
/// first observer encountered is an iteration-order bug." Both of gate 1's
/// Troopers see gate 2's unit, 100 m in front of both, on tick 1; both are
/// recorded, in either storage order.
#[test]
fn first_contact_is_recorded_for_every_observer() {
    for reverse in [false, true] {
        let log = Calls::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            arena(),
            vec![
                side(1, vec![(2, UnitChoice::Trooper)], holds, &log),
                side(2, vec![(1, UnitChoice::Trooper)], holds, &log),
            ],
            4,
        )
        .unwrap();
        run_to(&mut s, 0);
        place(&mut s, 2, 0, Vec2::new(215.0, 110.0));
        if reverse {
            s.units.reverse();
        }
        run_to(&mut s, 1);
        let m = s.metrics();
        assert_eq!(m.units[&(1, 0)].first_contact, Some(1));
        assert_eq!(m.units[&(1, 1)].first_contact, Some(1));
        assert_eq!(m.teams[&1].first_contact, Some(1));
        assert_eq!(m.first_contact, Some(1));
        // Gate 2's unit, facing west at them, sees them too.
        assert_eq!(m.units[&(2, 0)].first_contact, Some(1));
    }
}

/// S21: "Independent hash mutations of a pending report, a broadcast, a
/// contribution history, a deduction and the closure flag." Each mutation
/// alone changes the state hash, and so do the ending and the metrics.
#[test]
fn the_hash_covers_scores_broadcasts_closure_and_metrics() {
    let log = Calls::default();
    let mut s = mortars(holds, &log, 6000);
    let at = pos(&s, 2, 0);
    lob_at(&mut s, 5, (1, 0, 0), 1, at);
    run_to(&mut s, 5);
    let base = s.state_hash();
    type Mutation = Box<dyn Fn(&mut Segment)>;
    let mutants: Vec<Mutation> = vec![
        Box::new(|s| {
            let i = index(s, 2, 0);
            s.units[i].ledger.reboot(1);
        }),
        // F8: one contribution-map entry alone, the life map and the total.
        Box::new(|s| {
            let i = index(s, 2, 0);
            *s.units[i].ledger.maps_mut().0.values_mut().next().unwrap() += ratio(1, 7);
        }),
        Box::new(|s| {
            let i = index(s, 2, 0);
            *s.units[i].ledger.maps_mut().1.values_mut().next().unwrap() += ratio(1, 7);
        }),
        // F1, F2, F3: the scoring record, a unit line, the tick limit.
        Box::new(|s| {
            let c = s.scoring.contributions.values_mut().next().unwrap();
            *c.shares.get_mut(&Share::Hit).unwrap() += ratio(1, 7);
        }),
        Box::new(|s| {
            s.scoring.contributions.values_mut().next().unwrap().removed += ratio(1, 7);
        }),
        Box::new(|s| {
            let source = *s
                .scoring
                .contributions
                .keys()
                .next()
                .map(|(k, _)| k)
                .unwrap();
            s.scoring.fouls.insert((source, (2, 0)), Credit::zero());
        }),
        Box::new(|s| {
            *s.metrics
                .unit(1, 0)
                .refusals
                .entry(Refusal::NotReady)
                .or_insert(0) += 1;
        }),
        Box::new(|s| s.rules.params.segment_ticks = 6001),
        Box::new(|s| s.scores.get_mut(&1).unwrap().fouls += ratio(1, 3)),
        Box::new(|s| s.scores.get_mut(&2).unwrap().friendly += ratio(1, 3)),
        Box::new(|s| s.firing_closed = Some(5)),
        Box::new(|s| {
            s.ending = Some(Ending {
                reason: EndReason::TickLimit,
                last_tick: 5,
                tick_limit: 6000,
                contenders: vec![1, 2],
                bonus: None,
            })
        }),
        Box::new(|s| s.metrics.first_contact = Some(3)),
        Box::new(|s| s.metrics.team(1).requests += 1),
        Box::new(|s| s.scripted_any = true),
        Box::new(|s| {
            let gate1 = s.teams.iter().position(|t| t.id.0 == 1).unwrap();
            s.teams[gate1].picture.broadcasts_mut().push(Broadcast {
                tick: 5,
                teams: vec![],
            });
        }),
    ];
    for (n, mutate) in mutants.iter().enumerate() {
        let mut copy = mortars(holds, &log, 6000);
        lob_at(&mut copy, 5, (1, 0, 0), 1, at);
        run_to(&mut copy, 5);
        assert_eq!(copy.state_hash(), base, "rebuilt {n}");
        mutate(&mut copy);
        assert_ne!(copy.state_hash(), base, "mutation {n}");
    }
}

/// S12: "Scripted hits are engine test inputs. A segment containing
/// scripted hits is a non-competitive simulation and must not produce an
/// official score." They also earn nobody anything.
#[test]
fn scripted_hits_make_a_segment_unscored_and_earn_nothing() {
    let log = Calls::default();
    let mut s = mortars(holds, &log, 6000);
    assert!(s.scored());
    s.script_hits([hit(5, 2, 0, 3)]);
    assert!(!s.scored());
    run_to(&mut s, 5);
    assert!(s.scores().iter().all(|x| x.raw().is_zero()));
    assert!(s.picture(2).unwrap().hit_reports.is_empty());
}

/// S12: "For C5, retain the existing timing test and add a scored
/// counterpart with attributed prior contributions." Gate 1's Trooper (6
/// IP, V = 137) loses 4 to gate 2's lobs on tick 3; on tick 6 a gate 2
/// lob of 2 and a gate 3 lob of 2 land together on its last
/// 2 (`P = 4`, `q = 1` each): it is stunned. Gate 2 removed 5 of 6, gate 3
/// 1: shares `0.5 × 137 × 5/6` and `0.5 × 137 / 6`.
#[test]
fn c5_scored_counterpart_with_prior_contributions() {
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            side(1, vec![(1, UnitChoice::Trooper)], holds, &log),
            side(2, vec![(1, twin_mortar())], holds, &log),
            side(3, vec![(1, twin_mortar())], holds, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    let target = Vec2::new(500.0, 300.0);
    place(&mut s, 1, 0, target);
    volley(&mut s, 3, (2, 0), target, 4);
    lob_at(&mut s, 6, (2, 0, 0), 4, target);
    lob_at(&mut s, 6, (3, 0, 0), 4, target);
    run_to(&mut s, 6);
    assert_eq!(
        s.events().last().map(|e| (e.tick, e.change)),
        Some((6, Change::Stunned))
    );
    assert_eq!(score(&s, 2).gross(), ratio(685, 12));
    assert_eq!(score(&s, 3).gross(), ratio(137, 12));
    assert_eq!(s.metrics().teams[&2].ip_removed, whole(5));
    assert_record_reproduces_scores(&s);
}

/// F8: C5's scored counterpart with a real beam alongside a landing lob.
/// Gate 1's Trooper (6 IP, V = 137) loses 4 to gate 2's lobs on tick 3; on
/// tick 6 gate 3's minimum armed unit, 50 m west of it, hits it with its B1
/// (power 1) while a gate 2 lob of 2 lands: `P = 3` on its last 2, so `q =
/// 2/3` for the beam and `4/3` for the lob, and it is stunned by both
/// weapons. The stun is classed "mixed"; gate 3's credit is all beam
/// credit and gate 2's all lob credit.
#[test]
fn c5_with_a_beam_and_a_lob_on_the_stunning_tick() {
    fn shoot(_: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 6 {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            side(1, vec![(1, UnitChoice::Trooper)], holds, &log),
            side(2, vec![(1, twin_mortar())], holds, &log),
            side(3, vec![(1, minimum_armed())], shoot, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    let target = Vec2::new(500.0, 300.0);
    place(&mut s, 1, 0, target);
    place(&mut s, 3, 0, Vec2::new(450.0, 300.0));
    volley(&mut s, 3, (2, 0), target, 4);
    lob_at(&mut s, 6, (2, 0, 0), 4, target);
    run_to(&mut s, 6);
    assert!(
        matches!(s.shots()[0].outcome, BeamOutcome::Hit { gate: 1, .. }),
        "{:?}",
        s.shots()
    );
    assert_eq!(
        s.events().last().map(|e| (e.tick, e.change)),
        Some((6, Change::Stunned))
    );
    let m = s.metrics();
    assert_eq!(m.stuns[0].cause(), Some("mixed"));
    // Hit shares 0.4 × 137 × q / 6; the stun pot 13.7 by 4 + 4/3 and 2/3.
    let beam_credit =
        ratio(2, 5) * whole(137) * ratio(2, 3) / whole(6) + ratio(137, 10) * ratio(2, 3) / whole(6);
    assert_eq!(m.teams[&3].by_weapon[&Weapon::Beam].hostile, beam_credit);
    assert!(!m.teams[&3].by_weapon.contains_key(&Weapon::Lob));
    assert_eq!(
        m.teams[&2].by_weapon[&Weapon::Lob].hostile,
        score(&s, 2).gross()
    );
    assert!(!m.teams[&2].by_weapon.contains_key(&Weapon::Beam));
    assert_eq!(m.units[&(3, 0)].beams.valid, 1);
    assert_eq!(m.units[&(3, 0)].ip_removed, ratio(2, 3));
    assert_record_reproduces_scores(&s);
    assert_units_reconcile(&s);
}

// ------------------------------------------------------------------ S19 ----

/// ref-9 §9.6 [council]: "For every accepted lob, record whether the team's
/// ordinary picture on the launch tick contained a current observation of
/// a non-disabled enemy whose observed centre was within one blast radius
/// of the accepted aim point [...]" and "Independently record whether the
/// same neighbourhood contains at least one non-disabled enemy contact last
/// observed before the launch tick. A launch may have both a current
/// contact and a stale contact at aim. Count it as stale-only when the
/// latter is present and the former is absent." Gate 1's Trooper sees gate
/// 2's two units at (215, 95) and (215, 125); gate 1's twin mortar, out of
/// sight at (60, 300), lobs at the first and at empty ground on tick 2. The
/// second unit is then moved out of every sensor, and on tick 90 the mortar
/// lobs between the two (current and stale, F5's fourth case) and just
/// beyond the second's last place (stale only).
#[test]
fn every_accepted_lob_is_classed_by_the_contacts_at_its_aim() {
    fn lobs(k: usize, v: &View) -> Vec<FireRequest> {
        let at = |emitter, x, y| FireRequest {
            emitter,
            aim: Aim::Point(Vec2::new(x, y)),
            target: None,
        };
        match (k, v.tick) {
            (1, 2) => vec![at(0, 215.0, 90.0), at(1, 215.0, 400.0)],
            (1, 90) => vec![at(0, 215.0, 110.0), at(1, 215.0, 140.0)],
            _ => Vec::new(),
        }
    }
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            side(
                1,
                vec![(1, UnitChoice::Trooper), (1, twin_mortar())],
                lobs,
                &log,
            ),
            side(2, vec![(2, UnitChoice::Trooper)], holds, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    place(&mut s, 1, 1, Vec2::new(60.0, 300.0));
    place(&mut s, 2, 0, Vec2::new(215.0, 95.0));
    place(&mut s, 2, 1, Vec2::new(215.0, 125.0));
    run_to(&mut s, 2);
    place(&mut s, 2, 1, Vec2::new(900.0, 550.0));
    run_to(&mut s, 90);
    let class = |emitter, launch_tick| {
        s.metrics().aim[&Source {
            gate: 1,
            roster_index: 1,
            emitter,
            launch_tick,
            weapon: Weapon::Lob,
        }]
    };
    let aim = |current, stale| AimRecord { current, stale };
    assert_eq!(class(0, 2), aim(true, false));
    assert_eq!(class(1, 2), aim(false, false));
    assert_eq!(class(0, 90), aim(true, true));
    assert_eq!(class(1, 90), aim(false, true));
    assert_eq!(class(0, 90).class(), AimContact::Current);
    assert_eq!(class(1, 90).class(), AimContact::StaleOnly);
    assert_eq!(class(1, 2).class(), AimContact::None);
    let blind = &s.metrics().teams[&1].blind;
    assert_eq!(
        (
            blind.current,
            blind.launches,
            blind.stale_only,
            blind.with_stale
        ),
        (2, 2, 1, 2)
    );
    assert_eq!(s.metrics().teams[&1].lobs_launched, 4);
    assert_eq!(s.metrics().units[&(1, 1)].lobs_launched, 4);
}

/// F2: one line for every roster position, with requests and refusals by
/// reason kept per unit. Gate 1's three minimum armed units: the first
/// asks for an emitter it does not have, the second names its B1 twice on
/// one tick (the second request is refused as a duplicate), and the third
/// does nothing. The lines differ, and they add up to the team's.
#[test]
fn every_unit_keeps_its_own_requests_and_refusals() {
    fn ask(k: usize, v: &View) -> Vec<FireRequest> {
        match (k, v.tick) {
            (0, 50) => vec![beam(7, 0.0)],
            (1, 50) => vec![beam(0, PI), beam(0, PI)],
            _ => Vec::new(),
        }
    }
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            side(1, vec![(3, minimum_armed())], ask, &log),
            side(2, vec![(1, minimum_unit())], holds, &log),
        ],
        4,
    )
    .unwrap();
    // G3: every line exists, at its defaults, before the first step.
    assert_eq!(
        s.metrics().units.keys().copied().collect::<Vec<_>>(),
        vec![(1, 0), (1, 1), (1, 2), (2, 0)]
    );
    assert!(s
        .metrics()
        .units
        .values()
        .all(|u| *u == UnitTally::default()));
    run_to(&mut s, 50);
    let m = s.metrics();
    assert_eq!(m.units.len(), 4, "every roster position, from the start");
    let u = |k: usize| &m.units[&(1, k)];
    assert_eq!(u(0).requests, 1);
    assert_eq!(u(0).refusals, BTreeMap::from([(Refusal::NoSuchEmitter, 1)]));
    assert_eq!(u(1).requests, 2);
    assert_eq!(u(1).refusals, BTreeMap::from([(Refusal::Duplicate, 1)]));
    assert_eq!(
        u(1).beams.blocked() + u(1).beams.edge + u(1).beams.expired,
        1
    );
    assert_eq!(u(2), &UnitTally::default(), "the third did nothing");
    assert_eq!(m.units[&(2, 0)], UnitTally::default());
    assert_ne!(u(0).refusals, u(1).refusals);
    assert_units_reconcile(&s);
}

/// F8: ref-9 §2's grid on Crossroads (1400 × 900): `column = min(3,
/// floor(4x/W))`, `row = min(3, floor(4y/H))`. A centre exactly on an
/// internal grid line belongs to the cell below or to the right of it
/// (field y increases downward; checkpoint 3 review G2). One a hair short
/// belongs to the cell before; the far edges stay in the last cell.
#[test]
fn crossroads_grid_lines_fall_in_the_higher_cell() {
    let f = Field::crossroads();
    let cell = |x: f64, y: f64| BroadcastCell::of(Vec2::new(x, y), f.width, f.height);
    let at = |row, column| BroadcastCell { row, column };
    let below = |v: f64| v - v * f64::EPSILON * 4.0;
    assert_eq!((f.width, f.height), (1400.0, 900.0));
    assert_eq!(cell(350.0, 225.0), at(1, 1));
    assert_eq!(cell(below(350.0), below(225.0)), at(0, 0));
    assert_eq!(cell(350.0, below(225.0)), at(0, 1));
    assert_eq!(cell(700.0, 450.0), at(2, 2));
    assert_eq!(cell(below(700.0), below(450.0)), at(1, 1));
    assert_eq!(cell(1050.0, 675.0), at(3, 3));
    assert_eq!(cell(1400.0, 900.0), at(3, 3));
    assert_eq!(cell(0.0, 0.0), at(0, 0));
}

/// F7: S7's zero-cost case through a real segment. Ruleset v10 §9.2
/// [council]: "If stun grace would prevent the corresponding friendly lob
/// from producing a valid hit, the foul's deduction is zero." Gate 1's
/// minimum armed unit at (300, 250) fires its B1 (power 1) down into its
/// teammate, a Trooper at (300, 300), on tick 5 (active), 40 (stunned on 10
/// by gate 2's lobs, in grace to 69) and 75 (after grace). On 5 the
/// hypothetical friendly lob would earn `0.4 × 137 / 6`, so `Q` rises by
/// 1.5 times that, 137/10. On 40 `Q` is unchanged. On 75 the hypothetical
/// lob would disable the stunned Trooper: its remaining `D = 68.5`, half as
/// gate 1's finishing share (gate 2 holds every cumulative contribution),
/// so `Q` rises by `1.5 × 34.25`. The real Trooper's ledger is untouched by
/// every foul.
#[test]
fn a_foul_in_grace_costs_nothing_and_one_after_grace_costs_the_finish() {
    fn down(k: usize, v: &View) -> Vec<FireRequest> {
        if k == 1 && [5, 40, 75].contains(&v.tick) {
            vec![beam(0, -PI / 2.0)]
        } else {
            Vec::new()
        }
    }
    let log = Calls::default();
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            side(
                1,
                vec![(1, UnitChoice::Trooper), (1, minimum_armed())],
                down,
                &log,
            ),
            side(2, vec![(1, twin_mortar())], holds, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    let target = Vec2::new(300.0, 300.0);
    place(&mut s, 1, 0, target);
    place(&mut s, 1, 1, Vec2::new(300.0, 250.0));
    volley(&mut s, 10, (2, 0), target, 6);
    let q = |s: &Segment| score(s, 1).fouls;
    let ledger = |s: &Segment| s.units[index(s, 1, 0)].ledger.clone();
    let mut expected = Credit::zero();
    for (tick, rise) in [
        (5, ratio(137, 10)),
        (40, Credit::zero()),
        (75, ratio(3, 2) * ratio(137, 4)),
    ] {
        run_to(&mut s, tick - 1);
        assert_eq!(q(&s), expected, "before {tick}");
        let before = ledger(&s);
        run_to(&mut s, tick);
        expected += &rise;
        assert_eq!(q(&s), expected, "after {tick}");
        assert_eq!(ledger(&s), before, "the real target's ledger, {tick}");
    }
    let outcomes: Vec<(u32, bool)> = s
        .shots()
        .iter()
        .map(|x| match x.outcome {
            BeamOutcome::Foul {
                roster_index: 0,
                in_grace,
                ..
            } => (x.tick, in_grace),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(outcomes, vec![(5, false), (40, true), (75, false)]);
    assert_eq!(
        s.units()
            .into_iter()
            .find(|u| u.gate == 1 && u.roster_index == 0)
            .unwrap()
            .life,
        Life::Stunned { since: 10 }
    );
    let costs: Vec<Credit> = s.scoring_record().fouls.values().cloned().collect();
    assert_eq!(
        costs,
        vec![ratio(137, 10), Credit::zero(), ratio(411, 8)],
        "each offending beam's deduction, zero included"
    );
    assert_record_reproduces_scores(&s);
    assert_units_reconcile(&s);
}

/// Sprint 006 pre-build review, acceptance "Firing closure": "A due coach
/// and active controllers still run while outstanding lobs keep a closed
/// segment alive. No call occurs after segment end." Ruleset v11 §8 T1
/// [council]: the coach runs "on each such tick played, irrespective of
/// how many of its units are active or whether firing has closed". The
/// scene of `closure_refuses_new_shots_and_waits_for_lobs_in_flight`: firing
/// closes on 65 and the last lob lands on 80.
#[test]
fn coaches_and_controllers_run_until_the_last_lob_lands() {
    type Ticks = Rc<RefCell<Vec<u32>>>;
    struct Watch(Ticks);
    impl Coach for Watch {
        fn orders(&mut self, v: &CoachView, _: &mut [Option<Order>], _: &mut dyn Draws) {
            self.0.borrow_mut().push(v.tick);
        }
    }
    struct Watching(Standers, Ticks);
    impl TeamProgram for Watching {
        fn name(&self) -> &str {
            "watching"
        }
        fn version(&self) -> &str {
            "0"
        }
        fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
            self.0.controller(setup)
        }
        fn coach(&self, _: &CoachSetup) -> Option<Box<dyn Coach>> {
            Some(Box::new(Watch(self.1.clone())))
        }
    }
    let log = Calls::default();
    let coach = Ticks::default();
    let mut rules = duel_rules();
    rules.params.coach_period = 10;
    let mut s = Segment::new_unvalidated(
        rules,
        arena(),
        vec![
            TeamEntry {
                entrant: 101,
                gate: 1,
                roster: Roster::from_groups("gate 1", vec![(1, twin_mortar())]),
                program: Box::new(Watching(Standers(1, holds, log.clone()), coach.clone())),
            },
            side(2, vec![(1, twin_mortar())], holds, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    stun_and_finish(&mut s, 2, 1);
    lob_at(&mut s, 80, (1, 0, 1), 40, Vec2::new(500.0, 500.0));
    while !s.finished() {
        s.step();
    }
    assert_eq!((s.firing_closed(), s.tick()), (Some(65), 81));
    assert_eq!(*coach.borrow(), (0..=80).step_by(10).collect::<Vec<u32>>());
    let ticks: Vec<u32> = log
        .borrow()
        .iter()
        .filter(|c| c.gate == 1)
        .map(|c| c.tick)
        .collect();
    assert_eq!(ticks, (0..=80).collect::<Vec<u32>>());
}
