//! Beams in the segment (WI 5550): firing requests, cooldowns and energy,
//! first contact, accuracy draws, fouls, the per-hit record (korg:5558 A2)
//! and fairness. Each test quotes the rule it checks.

use super::tests::{duel, duel_rules, entry, entry_with, hit, Still};
use super::*;
use crate::catalogue::BeamAccuracy;
use crate::field::{Gate, Inward};
use krobots_api::maths;

/// A firing plan: roster index and view to this tick's requests.
type Plan = fn(usize, &View) -> Vec<FireRequest>;

/// Moves at `speed` and fires by its plan.
struct Gunner {
    k: usize,
    plan: Plan,
    speed: f64,
}
impl Controller for Gunner {
    fn command(&mut self, _: &View, _: &mut dyn Draws) -> MoveCommand {
        MoveCommand {
            target_speed: self.speed,
            turn: 0.0,
        }
    }
    fn fire(&mut self, view: &View, _: &mut dyn Draws) -> Vec<FireRequest> {
        (self.plan)(self.k, view)
    }
}
struct Gunners(Plan, f64);
impl TeamProgram for Gunners {
    fn name(&self) -> &str {
        "gunners"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        let k = setup.roster_index;
        Box::new(Gunner {
            k,
            plan: self.0,
            speed: self.1,
        })
    }
}

fn gunners(gate: u32, units: usize, plan: Plan) -> TeamEntry {
    entry_with(gate, units, Box::new(Gunners(plan, 0.0)))
}

pub(super) fn beam(emitter: usize, heading: f64) -> FireRequest {
    FireRequest {
        emitter,
        aim: Aim::Heading(heading),
        target: None,
    }
}

/// The heading from one point to another (ref-8 §1: forward is
/// `(cos θ, −sin θ)`).
pub(super) fn aim(from: Vec2, to: Vec2) -> f64 {
    maths::atan2(-(to.y - from.y), to.x - from.x)
}

/// The accuracy draw a shot's event identity gives (ref-8 §4.9).
pub(super) fn draw(s: &Segment, t: u32, gate: u32, k: usize, emitter: usize) -> f64 {
    unit_draw(derive_seed(
        s.seed,
        &[
            BEAM_ACCURACY_PURPOSE,
            u64::from(t),
            unit_uid(TeamId(gate), k).0,
            emitter as u64,
        ],
    ))
}

pub(super) fn unit(s: &Segment, gate: u32, k: usize) -> UnitSummary {
    s.units()
        .into_iter()
        .find(|u| u.gate == gate && u.roster_index == k)
        .expect("deployed")
}

pub(super) fn index(s: &Segment, gate: u32, k: usize) -> usize {
    s.units
        .iter()
        .position(|u| u.team == TeamId(gate) && u.roster_index == k)
        .expect("deployed")
}

pub(super) fn run_to(s: &mut Segment, tick: u32) {
    while s.tick() <= tick {
        s.step();
    }
}

/// The Trooper's B2 (ref-8 §4.5): power 2, 220 m, cooldown 30, energy 18.
fn b2() -> crate::catalogue::BeamSpec {
    match Rules::ref9()
        .build(&crate::unit::UnitChoice::Trooper)
        .unwrap()
        .emitters[0]
    {
        Emitter::Beam(_, b) => b,
        Emitter::Lob(..) => unreachable!(),
    }
}

/// Gate 1's unit 0 (pad (115, 95)) fires east on tick 1 at gate 2's unit 0
/// (pad (150, 95)), standing still: it meets the footprint 27 m away and
/// rolls once. Ruleset §5.1: "An enemy it meets gets one accuracy roll";
/// ref-8 §4.5: hit when `u < p`, `p = 0.9 × (8 ÷ 8) × (1 − 0.6 × 27 ÷
/// 220)`. The roll is the shot's own derived draw. Seeds are tried until
/// both a hit and a miss have been seen; each is checked in full.
#[test]
fn a_beam_rolls_once_against_the_enemy_it_meets() {
    fn east_on_1(k: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 1 && k == 0 {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    let b = b2();
    assert_eq!(
        (b.power, b.range, b.cooldown, b.energy),
        (2, 220.0, 30, 18.0)
    );
    let p = BeamAccuracy::ref9().chance(8.0, 27.0, 220.0, 0.0);
    assert!((p - 0.9 * (1.0 - 0.6 * 27.0 / 220.0)).abs() < 1e-15);
    let (mut hits, mut misses) = (0, 0);
    for seed in 0..60u64 {
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![gunners(1, 1, east_on_1), entry(2, 1, || Box::new(Still))],
            seed,
        )
        .unwrap();
        run_to(&mut s, 1);
        let u = draw(&s, 1, 1, 0, 0);
        let shot = s.shots()[0];
        assert_eq!(s.shots().len(), 1);
        assert_eq!(
            (shot.tick, shot.gate, shot.roster_index, shot.emitter),
            (1, 1, 0, 0)
        );
        assert_eq!((shot.from, shot.heading), (Vec2::new(115.0, 95.0), 0.0));
        assert_eq!(unit(&s, 1, 0).energy, 250.0 - 18.0, "the shot's energy");
        let target = unit(&s, 2, 0);
        if u < p {
            hits += 1;
            assert_eq!(
                shot.outcome,
                BeamOutcome::Hit {
                    gate: 2,
                    roster_index: 0,
                    distance: 27.0,
                    chance: p,
                    draw: u
                }
            );
            // "A hit removes IP equal to the weapon's power"; the nonlethal
            // hit is kept in the per-hit record (A2).
            assert_eq!(target.ip, 4);
            assert_eq!(
                s.hits(),
                &[HitRecord {
                    tick: 1,
                    launch_tick: 1,
                    weapon: Weapon::Beam,
                    firer_gate: 1,
                    firer_roster_index: 0,
                    emitter: 0,
                    launch_pos: Vec2::new(115.0, 95.0),
                    target_gate: 2,
                    target_roster_index: 0,
                    power: 2,
                    valid: true,
                    target_life: Life::Active,
                }]
            );
        } else {
            misses += 1;
            assert_eq!(
                shot.outcome,
                BeamOutcome::Miss {
                    gate: 2,
                    roster_index: 0,
                    distance: 27.0,
                    chance: p,
                    draw: u
                }
            );
            assert_eq!(target.ip, 6);
            assert!(s.hits().is_empty());
        }
        assert!(s.events().is_empty());
    }
    assert!(hits > 0 && misses > 0, "{hits} hits, {misses} misses");
}

/// Ruleset §5.1 [agreed, v9]: "A miss ends the beam in V0." Two enemies
/// stand in line; whatever the roll, only the nearer one is met.
#[test]
fn a_miss_ends_the_beam() {
    fn east_on_1(k: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 1 && k == 0 {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    let mut f = duel();
    f.gates[1] = Gate::with_cell_pads(
        2,
        Rect::from_corners(Vec2::new(135.0, 80.0), Vec2::new(195.0, 110.0)),
        Inward::MinusX,
        30.0,
    );
    let mut missed = false;
    for seed in 0..60u64 {
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            f.clone(),
            vec![gunners(1, 1, east_on_1), entry(2, 2, || Box::new(Still))],
            seed,
        )
        .unwrap();
        run_to(&mut s, 1);
        let near = s
            .units()
            .into_iter()
            .find(|u| u.gate == 2 && u.pos == Vec2::new(150.0, 95.0))
            .unwrap()
            .roster_index;
        let far = 1 - near;
        match s.shots()[0].outcome {
            BeamOutcome::Miss { roster_index, .. } => {
                missed = true;
                assert_eq!(roster_index, near);
            }
            BeamOutcome::Hit { roster_index, .. } => assert_eq!(roster_index, near),
            other => panic!("{other:?}"),
        }
        assert_eq!(unit(&s, 2, far).ip, 6, "the far enemy is never met");
        if missed {
            return;
        }
    }
    panic!("no miss in 60 seeds");
}

/// Ruleset §5.1 v9 [council]: "A beam meeting a blocking teammate ends
/// there without an accuracy roll. It records a beam foul even if the
/// teammate is stunned. If stun grace would prevent the corresponding
/// friendly lob from producing a valid hit, the foul's deduction is zero."
/// Gate 1's unit 1 (115, 125) fires up the screen at its teammate (115,
/// 95), 22 m to the footprint: on tick 1 (active), on 31 (stunned on 3, in
/// grace until 63) and on 70 (after grace).
#[test]
fn a_beam_meeting_a_teammate_is_a_foul_without_a_roll() {
    fn up(k: usize, v: &View) -> Vec<FireRequest> {
        if k == 1 && [1, 31, 70].contains(&v.tick) {
            vec![beam(0, PI / 2.0)]
        } else {
            Vec::new()
        }
    }
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![gunners(1, 2, up), entry(2, 2, || Box::new(Still))],
        5,
    )
    .unwrap();
    s.script_hits([hit(3, 1, 0, 99)]);
    run_to(&mut s, 75);
    let fouls: Vec<(u32, BeamOutcome)> = s.shots().iter().map(|x| (x.tick, x.outcome)).collect();
    let foul = |in_grace| BeamOutcome::Foul {
        roster_index: 0,
        distance: 22.0,
        in_grace,
    };
    assert_eq!(
        fouls,
        vec![(1, foul(false)), (31, foul(true)), (70, foul(false))]
    );
    // No tag: the teammate's IP and life follow the scripted stun alone.
    assert!(s.hits().is_empty());
    assert_eq!(unit(&s, 1, 0).life, Life::Stunned { since: 3 });
    assert_eq!(s.events().len(), 1);
}

/// Ruleset §4 v9 [council]: "A stunned unit's footprint continues to block
/// beams throughout stun grace. An enemy beam meeting it uses the ordinary
/// accuracy rule. A successful roll [...] during grace produces no valid
/// hit, IP change [...] and does not restart either timer. Once grace ends,
/// any valid hit disables the still-stunned unit." Then: "Disabled units
/// [...] block nothing and are ignored when weapons resolve" — the next
/// beam runs on to the field edge, 185 m away. The seed is one whose draws
/// hit on ticks 2 and 62. Gate 2's second unit, on its pad (150, 125) off
/// the beam's line, keeps gate 2 in contention so play goes on (S12).
#[test]
fn a_stunned_enemy_blocks_and_rolls_and_a_disabled_marker_is_ignored() {
    fn east(k: usize, v: &View) -> Vec<FireRequest> {
        if k == 0 && [2, 62, 92].contains(&v.tick) {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    let p = BeamAccuracy::ref9().chance(8.0, 27.0, 220.0, 0.0);
    let build = |seed| {
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![gunners(1, 1, east), entry(2, 2, || Box::new(Still))],
            seed,
        )
        .unwrap();
        s.script_hits([hit(1, 2, 0, 99)]);
        s
    };
    let mut s = (0..100u64)
        .map(build)
        .find(|s| draw(s, 2, 1, 0, 0) < p && draw(s, 62, 1, 0, 0) < p)
        .expect("a seed that hits twice");
    run_to(&mut s, 2);
    assert!(matches!(s.shots()[0].outcome, BeamOutcome::Hit { distance, .. } if distance == 27.0));
    let in_grace = s.hits()[0];
    assert!(!in_grace.valid);
    assert_eq!(in_grace.target_life, Life::Stunned { since: 1 });
    assert_eq!(unit(&s, 2, 0).life, Life::Stunned { since: 1 });
    run_to(&mut s, 62);
    let finish = s.hits()[1];
    assert!(finish.valid);
    assert_eq!(finish.target_life, Life::Stunned { since: 1 });
    assert_eq!(
        s.events().last().copied(),
        Some(LifeEvent {
            tick: 62,
            gate: 2,
            roster_index: 0,
            change: Change::Disabled { from_active: false },
            valid_hits: 1,
        })
    );
    run_to(&mut s, 92);
    assert_eq!(s.shots()[2].outcome, BeamOutcome::Edge { distance: 185.0 });
    assert_eq!(s.hits().len(), 2);
}

/// Ruleset §2: a protected unit "cannot sense or fire. It occupies space
/// for movement but does not obstruct vision or beams". ref-8 §4.9: a
/// request refused for protection "is an ordinary refusal and incurs no
/// fault". Units deploy 70 ticks apart, so on tick 80 gate 1's unit 1 is
/// protected and unit 0 is not: unit 0's beam down the screen passes
/// through unit 1 to the edge, 125 m away; unit 1's own request is refused.
#[test]
fn a_protected_unit_neither_fires_nor_blocks_a_beam() {
    fn down(_: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 80 {
            vec![beam(0, -PI / 2.0)]
        } else {
            Vec::new()
        }
    }
    let mut rules = Rules::ref9();
    rules.params.deployment_interval = 70;
    let mut s = Segment::new_unvalidated(
        rules,
        duel(),
        vec![gunners(1, 2, down), entry(2, 2, || Box::new(Still))],
        5,
    )
    .unwrap();
    run_to(&mut s, 80);
    assert!(!unit(&s, 1, 0).protected && unit(&s, 1, 1).protected);
    assert_eq!(s.shots().len(), 1, "{:?}", s.shots());
    assert_eq!(s.shots()[0].roster_index, 0);
    assert_eq!(s.shots()[0].outcome, BeamOutcome::Edge { distance: 125.0 });
    assert_eq!(unit(&s, 1, 1).command_faults, 0);
    assert_eq!(unit(&s, 1, 1).energy, 250.0, "a refusal spends nothing");
}

/// ref-8 §4.5 [council]: "A closed launch pad counts as an obstacle." Gate
/// 2's second unit deploys on tick 50; until then its pad (150, 125), a
/// 12 m disc, stops gate 1's beam aimed at it; from then on the unit
/// standing on it is met instead, 8 m farther in.
#[test]
fn a_closed_launch_pad_stops_a_beam() {
    fn at_pad(k: usize, v: &View) -> Vec<FireRequest> {
        let to = Vec2::new(150.0, 125.0);
        if k == 0 && [1, 51].contains(&v.tick) {
            vec![beam(0, aim(v.me.pos, to))]
        } else {
            Vec::new()
        }
    }
    let mut rules = duel_rules();
    rules.params.deployment_interval = 50;
    let mut s = Segment::new_unvalidated(
        rules,
        duel(),
        vec![gunners(1, 1, at_pad), entry(2, 2, || Box::new(Still))],
        5,
    )
    .unwrap();
    run_to(&mut s, 51);
    let centre = Vec2::new(115.0, 95.0).dist(Vec2::new(150.0, 125.0));
    match s.shots()[0].outcome {
        BeamOutcome::Obstacle { distance } => assert!((distance - (centre - 12.0)).abs() < 1e-9),
        other => panic!("{other:?}"),
    }
    match s.shots()[1].outcome {
        BeamOutcome::Hit {
            roster_index: 1,
            distance,
            ..
        }
        | BeamOutcome::Miss {
            roster_index: 1,
            distance,
            ..
        } => assert!((distance - (centre - 8.0)).abs() < 1e-9),
        other => panic!("{other:?}"),
    }
}

/// ref-8 §4.9 [council], request by request. "A request for a nonexistent
/// emitter, a request of the wrong kind, a non-finite aim or a second
/// request for the same emitter in one tick is refused and records one
/// controller fault. Only the first request naming an existing emitter is
/// considered for that emitter, even if refused. [...] A request refused
/// for range, readiness, protection or insufficient energy is an ordinary
/// refusal and incurs no fault. No refusal spends energy or starts a
/// cooldown." And §4.9: "A shot on tick `t` from an emitter with cooldown
/// `C` makes that emitter ready again on tick `t + C`."
#[test]
fn firing_requests_are_taken_faulted_and_refused_as_ruled() {
    fn plan(k: usize, v: &View) -> Vec<FireRequest> {
        if k != 0 {
            return Vec::new();
        }
        let point = FireRequest {
            emitter: 0,
            aim: Aim::Point(Vec2::new(200.0, 95.0)),
            target: None,
        };
        match v.tick {
            // Nonexistent; wrong kind (names emitter 0); then a good request
            // for emitter 0, which is a second request for it.
            1 => vec![beam(5, 0.0), point, beam(0, 0.0)],
            2 => vec![beam(0, f64::NAN)],
            3 | 4 | 32 | 33 | 70 => vec![beam(0, PI)],
            _ => Vec::new(),
        }
    }
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![gunners(1, 1, plan), entry(2, 1, || Box::new(Still))],
        5,
    )
    .unwrap();
    run_to(&mut s, 2);
    assert_eq!(unit(&s, 1, 0).command_faults, 4);
    assert!(s.shots().is_empty());
    assert_eq!(unit(&s, 1, 0).energy, 250.0);
    run_to(&mut s, 3);
    let i = index(&s, 1, 0);
    assert_eq!(s.units[i].ready_on, vec![33]);
    assert_eq!(unit(&s, 1, 0).energy, 232.0);
    run_to(&mut s, 33);
    // Tick 4 and tick 32: not ready, refused without a fault; 33 fires.
    let ticks: Vec<u32> = s.shots().iter().map(|x| x.tick).collect();
    assert_eq!(ticks, vec![3, 33]);
    assert_eq!(unit(&s, 1, 0).command_faults, 4);
    // Too little energy on tick 70: refused, no fault, nothing spent.
    run_to(&mut s, 68);
    s.units[i].body.energy = 15.0;
    run_to(&mut s, 70);
    let ticks: Vec<u32> = s.shots().iter().map(|x| x.tick).collect();
    assert_eq!(ticks, vec![3, 33]);
    assert_eq!(unit(&s, 1, 0).energy, 15.0 + 2.0 * 1.2);
    assert_eq!(unit(&s, 1, 0).command_faults, 4);
    assert_eq!(s.units[i].ready_on, vec![63]);
}

/// Ruleset §4 v9 [council]: a reboot keeps "emitter cooldowns"; ref-8
/// §4.9: "Cooldowns keep running while a unit is stunned." Ruleset §10.1:
/// "A unit entitled to shoot in step 5 gets its shot even if it is stunned
/// in step 6." With a 10-tick reboot, gate 1's unit 0 fires on tick 0 and
/// asks every tick; it fires on 30 and is stunned in that tick's step 6,
/// reboots on 40, and fires next on 60, not on its reboot tick.
#[test]
fn cooldowns_run_through_a_stun_and_survive_the_reboot() {
    fn every_tick(k: usize, _: &View) -> Vec<FireRequest> {
        if k == 0 {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    let mut rules = duel_rules();
    rules.params.reboot_ticks = 10;
    let mut s = Segment::new_unvalidated(
        rules,
        duel(),
        vec![gunners(1, 1, every_tick), entry(2, 1, || Box::new(Still))],
        5,
    )
    .unwrap();
    s.script_hits([hit(30, 1, 0, 99)]);
    run_to(&mut s, 65);
    let ticks: Vec<u32> = s
        .shots()
        .iter()
        .filter(|x| x.gate == 1)
        .map(|x| x.tick)
        .collect();
    assert_eq!(ticks, vec![0, 30, 60]);
    let changes: Vec<(u32, Change)> = s
        .events()
        .iter()
        .filter(|e| e.gate == 1)
        .map(|e| (e.tick, e.change))
        .collect();
    assert_eq!(changes, vec![(30, Change::Stunned), (40, Change::Rebooted)]);
}

/// ref-8 §4.9 [council]: "A shot's random draws are derived from the
/// segment seed, launch tick, stable firing-unit identity, emitter number
/// and draw purpose. [...] The order of firing requests, the number of
/// other accepted shots and the order of impact resolution do not affect
/// those draws." Gate 1's unit 0 fires on tick 1 alone, and again with a
/// faulty request before it, its teammate firing and the enemy firing
/// back: its draw is the same, and is the one its event identity gives.
#[test]
fn a_shots_draw_depends_only_on_its_event_identity() {
    fn alone(k: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 1 && k == 0 {
            vec![beam(0, 0.0)]
        } else {
            Vec::new()
        }
    }
    fn crowded(k: usize, v: &View) -> Vec<FireRequest> {
        match (v.tick, k) {
            (1, 0) => vec![beam(3, 0.0), beam(0, 0.0)],
            (1, _) => vec![beam(0, 0.0)],
            _ => Vec::new(),
        }
    }
    fn back(_: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 1 {
            vec![beam(0, PI)]
        } else {
            Vec::new()
        }
    }
    let first = |s: &Segment| {
        s.shots()
            .iter()
            .find(|x| x.gate == 1 && x.roster_index == 0)
            .map(|x| x.outcome)
            .unwrap()
    };
    let draw_of = |o: BeamOutcome| match o {
        BeamOutcome::Hit { draw, .. } | BeamOutcome::Miss { draw, .. } => draw,
        other => panic!("{other:?}"),
    };
    for seed in [1u64, 2, 3, 99] {
        let mut a = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![gunners(1, 2, alone), entry(2, 2, || Box::new(Still))],
            seed,
        )
        .unwrap();
        let mut b = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![gunners(2, 2, back), gunners(1, 2, crowded)],
            seed,
        )
        .unwrap();
        run_to(&mut a, 1);
        run_to(&mut b, 1);
        assert_eq!(b.shots().len(), 4);
        assert_eq!(unit(&b, 1, 0).command_faults, 1);
        assert_eq!(draw_of(first(&a)), draw_of(first(&b)), "seed {seed}");
        assert_eq!(draw_of(first(&a)), draw(&a, 1, 1, 0, 0));
    }
}

/// WI 5550: "a shuffle test shows simultaneous exchanges of fire give the
/// same result in every team and unit order"; ruleset §10.1: "No team acts
/// first." Two teams of two Troopers stand facing each other and fire
/// whenever ready before tick 100 and from tick 240 (holding fire between,
/// so stunned units reboot), to tick 400:
/// hits, misses, stuns, reboots and disables on both sides, the same in
/// both team orders, under unit permutations every tick and with the
/// field's gate array reversed.
#[test]
fn exchanges_of_fire_replay_identically_under_every_shuffle() {
    fn ahead(_: usize, v: &View) -> Vec<FireRequest> {
        if v.tick < 100 || v.tick >= 240 {
            vec![beam(0, v.arena.inward)]
        } else {
            Vec::new()
        }
    }
    let mut first = None;
    for order in [[1u32, 2], [2, 1]] {
        for key in [None, Some(7u64), Some(8)] {
            for reverse in [false, true] {
                let mut f = duel();
                if reverse {
                    f.gates.reverse();
                }
                let entries = order.iter().map(|&g| gunners(g, 2, ahead)).collect();
                let mut s = Segment::new_unvalidated(duel_rules(), f, entries, 11).unwrap();
                while s.tick() < 400 {
                    if let Some(k) = key {
                        s.permute_units(k ^ u64::from(s.tick()));
                    }
                    s.step();
                }
                let got = (
                    s.units(),
                    s.shots().to_vec(),
                    s.hits().to_vec(),
                    s.events().to_vec(),
                    s.state_hash(),
                );
                match &first {
                    None => first = Some(got),
                    Some(f) => assert_eq!(&got, f, "{order:?} {key:?} {reverse}"),
                }
            }
        }
    }
    let (_, shots, hits, events, _) = first.unwrap();
    let count = |want: fn(&BeamOutcome) -> bool| shots.iter().filter(|x| want(&x.outcome)).count();
    assert!(count(|o| matches!(o, BeamOutcome::Hit { .. })) > 0);
    assert!(count(|o| matches!(o, BeamOutcome::Miss { .. })) > 0);
    assert!(hits.iter().any(|h| !h.valid), "a hit in grace");
    for gate in [1, 2] {
        assert!(events
            .iter()
            .any(|e| e.gate == gate && e.change == Change::Stunned));
    }
    assert!(events.iter().any(|e| e.change == Change::Rebooted));
    assert!(events
        .iter()
        .any(|e| matches!(e.change, Change::Disabled { .. })));
}

/// Cooldowns and the shot and hit logs are state: segments that differ
/// only in when one shot was fired differ in their hash.
#[test]
fn cooldowns_and_the_combat_logs_are_in_the_state_hash() {
    fn on_2(k: usize, v: &View) -> Vec<FireRequest> {
        if k == 0 && v.tick == 2 {
            vec![beam(0, PI / 2.0)]
        } else {
            Vec::new()
        }
    }
    fn on_3(k: usize, v: &View) -> Vec<FireRequest> {
        if k == 0 && v.tick == 3 {
            vec![beam(0, PI / 2.0)]
        } else {
            Vec::new()
        }
    }
    let run = |plan: Plan| {
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            duel(),
            vec![gunners(1, 1, plan), entry(2, 1, || Box::new(Still))],
            5,
        )
        .unwrap();
        run_to(&mut s, 40);
        s
    };
    let (a, b) = (run(on_2), run(on_3));
    // Energy has refilled to capacity in both by now; positions match.
    assert_eq!(a.units(), b.units());
    assert_ne!(a.state_hash(), b.state_hash());
}

use std::f64::consts::PI;

/// B1 (korg:5560) in a segment, friend and foe exchanged: gate 1's unit at
/// (300, 300) fires west along the common tangent of two M footprints
/// touching at (200, 300). Whichever team each belongs to, "the beam ends
/// without a hit or a foul" (ref-8 §4.5).
#[test]
fn a_tangent_tie_is_no_hit_and_no_foul_whoever_the_pair_belong_to() {
    fn west_on_1(k: usize, v: &View) -> Vec<FireRequest> {
        if v.tick == 1 && k == 0 {
            vec![beam(0, PI)]
        } else {
            Vec::new()
        }
    }
    let gate = |n: u32, pads: Vec<Vec2>| {
        let mut g = Gate::with_cell_pads(
            n,
            Rect::from_corners(Vec2::new(0.0, 0.0), Vec2::new(400.0, 400.0)),
            Inward::MinusX,
            200.0,
        );
        g.pads = pads;
        g
    };
    let (firer, up, down, away) = (
        Vec2::new(300.0, 300.0),
        Vec2::new(200.0, 292.0),
        Vec2::new(200.0, 308.0),
        Vec2::new(380.0, 40.0),
    );
    for (one, two) in [
        (vec![firer, away], vec![up, down]),
        (vec![firer, up], vec![down, away]),
        (vec![firer, down], vec![up, away]),
        (vec![firer, away], vec![down, up]),
    ] {
        let f = Field {
            name: "tangent".into(),
            width: 400.0,
            height: 400.0,
            gates: vec![gate(1, one.clone()), gate(2, two.clone())],
            obstacles: vec![],
        };
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            f,
            vec![gunners(1, 2, west_on_1), entry(2, 2, || Box::new(Still))],
            5,
        )
        .unwrap();
        run_to(&mut s, 1);
        match s.shots()[0].outcome {
            BeamOutcome::Tie { distance } => assert!((distance - 100.0).abs() <= 1e-9),
            other => panic!("{one:?} {two:?}: {other:?}"),
        }
        assert!(s.hits().is_empty());
    }
}

/// B7 (korg:5560): a fault is recorded per malformed firing request, so a
/// controller can now raise many a tick; the per-unit count is a `u64`
/// (this did not compile while it was a `u32`), and 500 bad requests on one
/// tick are all counted.
#[test]
fn fault_counts_are_wide_and_count_every_bad_request() {
    fn junk(k: usize, v: &View) -> Vec<FireRequest> {
        if k == 0 && v.tick == 1 {
            (0..500).map(|_| beam(9, 0.0)).collect()
        } else {
            Vec::new()
        }
    }
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        duel(),
        vec![gunners(1, 1, junk), entry(2, 1, || Box::new(Still))],
        5,
    )
    .unwrap();
    run_to(&mut s, 1);
    let faults: u64 = unit(&s, 1, 0).command_faults;
    assert_eq!(faults, 500);
    let i = index(&s, 1, 0);
    s.units[i].command_faults = u64::from(u32::MAX) + 1;
    assert_eq!(unit(&s, 1, 0).command_faults, 1 << 32);
}
