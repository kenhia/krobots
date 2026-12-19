//! Lobs in the segment (WI 5551): aim limits, flight, scatter, the blast
//! and its records, and fairness. Each test quotes the rule it checks.

use super::combat_tests::{index, run_to, unit};
use super::firing_tests::{energy_after_recharge, idle, lob, recorders, seen};
use super::tests::{duel_rules, hit};
use super::*;
use crate::config::MatchParams;
use crate::field::{Gate, Inward};
use crate::lob::{impact, scatter_draws};
use crate::reference::{heavy, light_mortar};
use crate::unit::UnitChoice;

/// A 1000 × 600 field with gate 1 around x = 115 and gate 2 around
/// x = 415, 300 m apart: inside a mortar's reach. Pads at (115, 95),
/// (115, 125), (415, 95) and (415, 125). Not a valid field.
fn range_field() -> Field {
    let rect = |x0, y0, x1, y1| Rect::from_corners(Vec2::new(x0, y0), Vec2::new(x1, y1));
    Field {
        name: "range".into(),
        width: 1000.0,
        height: 600.0,
        gates: vec![
            Gate::with_cell_pads(1, rect(100.0, 80.0, 130.0, 140.0), Inward::PlusX, 30.0),
            Gate::with_cell_pads(2, rect(400.0, 80.0, 430.0, 140.0), Inward::MinusX, 30.0),
        ],
        obstacles: vec![],
    }
}

fn still(_: usize, _: &View) -> f64 {
    0.0
}

/// The result of one light mortar's single request on tick 1, from its pad
/// at (115, 95).
fn request_once(aim: Vec2) -> FireResult {
    let (one, log) = recorders(
        1,
        light_mortar(),
        1,
        move |_, v| {
            if v.tick == 1 {
                vec![lob(aim.x, aim.y)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        range_field(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    run_to(&mut s, 2);
    assert_eq!(unit(&s, 1, 0).pos, Vec2::new(115.0, 95.0));
    seen(&log, 0, 2).results[0]
}

/// ref-8 §4.6: "The aim point must be inside the field, and its distance
/// from the firing unit's centre (after this tick's movement) must be
/// within the emitter's minimum and maximum range. A request that fails
/// either test is refused." §4.9 [council]: "The field boundary is a legal
/// aim point." L1: 120 m to 400 m.
#[test]
fn a_lob_aim_must_be_on_the_field_and_within_range() {
    let fired = FireResult::Fired;
    let range = FireResult::Refused(Refusal::AimOutOfRange);
    let off = FireResult::Refused(Refusal::AimOffField);
    let cases = [
        (Vec2::new(235.0, 95.0), fired),
        (Vec2::new(234.999, 95.0), range),
        (Vec2::new(515.0, 95.0), fired),
        (Vec2::new(515.001, 95.0), range),
        (Vec2::new(415.0, 0.0), fired),
        (Vec2::new(415.0, -0.001), off),
        (Vec2::new(-0.001, 95.0), off),
        (Vec2::new(0.0, 95.0), range),
        // Units and obstacles do not restrict it: aim at the enemy pad.
        (Vec2::new(415.0, 95.0), fired),
    ];
    for (aim, want) in cases {
        assert_eq!(request_once(aim), want, "{aim:?}");
    }
}

/// ref-8 §4.6: "A lob launched on tick `t` lands on tick `t + flight`."
/// Scatter: "With two independent uniform draws `u` and `v` in `[0, 1)`,
/// both derived from the shot's event identity", `ρ = 0.03 ×
/// launch_distance × sqrt(u)`, `φ = 2π × v`. Energy and cooldown as for
/// any emitter (L1: 40 and 80).
#[test]
fn a_lob_flies_for_its_flight_time_and_lands_where_its_draws_put_it() {
    let aim = Vec2::new(415.0, 95.0);
    let (one, log) = recorders(
        1,
        light_mortar(),
        1,
        move |_, v| {
            if v.tick == 1 || v.tick == 80 || v.tick == 81 {
                vec![lob(aim.x, aim.y)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        range_field(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        9,
    )
    .unwrap();
    run_to(&mut s, 0);
    let full = unit(&s, 1, 0).energy;
    run_to(&mut s, 1);
    assert_eq!(unit(&s, 1, 0).energy, full - 40.0 + 0.0);
    assert_eq!(s.units[index(&s, 1, 0)].ready_on, vec![81]);
    let (u, v) = scatter_draws(s.seed, 1, unit_uid(TeamId(1), 0).0, 0);
    let l = s.lobs()[0];
    assert_eq!(
        (l.tick, l.lands_on, l.aim, l.from),
        (1, 41, aim, Vec2::new(115.0, 95.0))
    );
    assert_eq!(l.impact, impact(aim, 300.0, 0.03, u, v));
    assert!(l.impact.dist(aim) <= 9.0);
    assert_eq!((l.power, l.blast_radius), (2, 20.0));
    run_to(&mut s, 40);
    assert_eq!(s.in_flight().len(), 1);
    run_to(&mut s, 41);
    assert!(s.in_flight().is_empty());
    run_to(&mut s, 82);
    assert_eq!(
        seen(&log, 0, 81).results,
        vec![FireResult::Refused(Refusal::NotReady)]
    );
    assert_eq!(seen(&log, 0, 82).results, vec![FireResult::Fired]);
}

/// Puts a lob in the air by hand, landing on `lands_on` at `at`: the blast
/// tests below fix the impact point rather than search for draws.
fn land(s: &mut Segment, lands_on: u32, (gate, k, emitter): (u32, usize, usize), at: Vec2) {
    s.in_flight.push(LobShot {
        tick: 0,
        lands_on,
        gate,
        roster_index: k,
        emitter,
        from: Vec2::new(1.0, 1.0),
        aim: at,
        impact: at,
        power: 2,
        blast_radius: 20.0,
    });
    s.in_flight.sort_by_key(LobShot::key);
}

fn place(s: &mut Segment, gate: u32, k: usize, at: Vec2) {
    let i = index(s, gate, k);
    s.units[i].body.pos = at;
}

/// WI 5551's regression cases (Astra, `ken-rulings-confirm-astra.md` R2)
/// and ref-8 §4.6: "The impact point may fall outside the field. It is not
/// clamped or redrawn; the blast tags whatever units it covers." "Every
/// unit whose centre is within the blast radius of the impact point takes
/// the full power. There is no roll." For a 20 m blast: impact at (-5,
/// 100) hits a unit at (10, 100); an L chassis 21 m away is unaffected
/// despite its footprint overlapping the blast; one exactly 20 m away is
/// hit.
#[test]
fn the_blast_reaches_unit_centres_wherever_it_lands() {
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        range_field(),
        vec![idle(1, light_mortar(), 1), idle(2, heavy(), 2)],
        3,
    )
    .unwrap();
    run_to(&mut s, 0);
    assert_eq!(unit(&s, 2, 0).pos, Vec2::new(415.0, 95.0));
    place(&mut s, 1, 0, Vec2::new(10.0, 100.0));
    place(&mut s, 2, 0, Vec2::new(321.0, 300.0));
    place(&mut s, 2, 1, Vec2::new(500.0, 320.0));
    land(&mut s, 1, (2, 0, 0), Vec2::new(-5.0, 100.0));
    land(&mut s, 1, (1, 0, 0), Vec2::new(300.0, 300.0));
    land(&mut s, 1, (1, 0, 1), Vec2::new(500.0, 300.0));
    run_to(&mut s, 1);
    let hits: Vec<(u32, usize, u32, u32, usize, u32, bool)> = s
        .hits()
        .iter()
        .map(|h| {
            (
                h.firer_gate,
                h.emitter,
                h.tick,
                h.target_gate,
                h.target_roster_index,
                h.power,
                h.valid,
            )
        })
        .collect();
    assert_eq!(
        hits,
        vec![(1, 1, 1, 2, 1, 2, true), (2, 0, 1, 1, 0, 2, true)],
        "the 21 m Heavy (radius {}) is untouched",
        unit(&s, 2, 0).ip
    );
    assert_eq!(unit(&s, 2, 0).ip, s.teams[1].roster.units[0].ip);
    // Not clamped: an impact at (-15, 100) is 25 m from the unit at (10,
    // 100) and misses it, though the field edge is 10 m away.
    land(&mut s, 2, (2, 0, 0), Vec2::new(-15.0, 100.0));
    run_to(&mut s, 2);
    assert_eq!(s.hits().len(), 2);
}

/// Ruleset §5.2: "**Lobs do friendly fire.**" "The blast tags every unit
/// whose centre is inside the radius, whatever cover stands between." The
/// shooter itself is no exception (WI 5551: "including friendly units and
/// the shooter itself"). One lob makes one record per unit it hits, by
/// target gate and roster position; a stunned unit in grace is in the blast
/// and takes no valid hit (ruleset §4 v9: "a lob blast during grace
/// produces no valid hit"); a protected unit and a disabled marker are not
/// in it.
#[test]
fn one_blast_tags_friend_foe_and_shooter_and_records_each() {
    let mut rules = duel_rules();
    rules.params.protection_ticks = 60;
    let mut s = Segment::new_unvalidated(
        rules,
        range_field(),
        vec![idle(1, light_mortar(), 2), idle(2, UnitChoice::Trooper, 2)],
        3,
    )
    .unwrap();
    // Lapse protection for all but gate 1's unit 1, which stays at its
    // pad inside its gate and so stays protected.
    run_to(&mut s, 0);
    for (gate, k) in [(1, 0), (2, 0), (2, 1)] {
        let i = index(&s, gate, k);
        s.units[i].protection = Protection::new(0, &no_grace());
    }
    // Gate 2's unit 1 is stunned on tick 1 (grace through tick 60).
    s.script_hits([hit(1, 2, 1, 6)]);
    run_to(&mut s, 1);
    // Around a blast at (115, 105): the shooter 18 m away, an enemy 15.8 m,
    // the stunned enemy 18 m, the protected teammate at its pad 20 m.
    let centre = Vec2::new(115.0, 105.0);
    place(&mut s, 1, 0, Vec2::new(100.0, 95.0));
    place(&mut s, 2, 0, Vec2::new(130.0, 100.0));
    place(&mut s, 2, 1, Vec2::new(100.0, 115.0));
    assert_eq!(unit(&s, 1, 1).pos.dist(centre), 20.0);
    land(&mut s, 2, (1, 0, 0), centre);
    run_to(&mut s, 2);
    assert!(unit(&s, 1, 1).protected);
    let hits: Vec<(u32, usize, bool, Life)> = s
        .hits()
        .iter()
        .map(|h| (h.target_gate, h.target_roster_index, h.valid, h.target_life))
        .collect();
    assert_eq!(
        hits,
        vec![
            (1, 0, true, Life::Active),
            (2, 0, true, Life::Active),
            (2, 1, false, Life::Stunned { since: 1 }),
        ]
    );
    assert_eq!(unit(&s, 1, 0).ip, s.teams[0].roster.units[0].ip - 2);
}

/// Rules whose deployment protection has already run out on tick 0.
fn no_grace() -> MatchParams {
    let mut p = Rules::ref8().params;
    p.protection_ticks = 0;
    p
}

/// A disabled marker is not in the blast ("Disabled markers [...] block
/// nothing", and take nothing: WI 5551), and a lob lands although its
/// shooter has been stunned since launch (ruleset §5.2: "The lob lands even
/// if its shooter is stunned or disabled meanwhile"). The lob is launched
/// on tick 40 and lands on 80; the shooter is stunned on 45; gate 2's unit
/// 1 is stunned on 2 and, after its 60-tick grace, disabled on 70.
#[test]
fn a_lob_lands_after_its_shooter_is_stunned_and_ignores_markers() {
    let (one, _) = recorders(
        1,
        light_mortar(),
        1,
        |_, v| {
            if v.tick == 40 {
                vec![lob(415.0, 95.0)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        range_field(),
        vec![one, idle(2, UnitChoice::Trooper, 2)],
        3,
    )
    .unwrap();
    s.script_hits([hit(2, 2, 1, 6), hit(45, 1, 0, 6), hit(70, 2, 1, 1)]);
    run_to(&mut s, 75);
    let landing = s.lobs()[0];
    assert_eq!(landing.lands_on, 80);
    assert!(matches!(unit(&s, 2, 1).life, Life::Disabled { .. }));
    assert!(matches!(unit(&s, 1, 0).life, Life::Stunned { .. }));
    place(&mut s, 2, 0, landing.impact + Vec2::new(10.0, 0.0));
    place(&mut s, 2, 1, landing.impact + Vec2::new(-10.0, 0.0));
    run_to(&mut s, 80);
    let lob_hits: Vec<(u32, u32, usize, u32)> = s
        .hits()
        .iter()
        .map(|h| (h.tick, h.target_gate, h.target_roster_index, h.launch_tick))
        .collect();
    assert_eq!(lob_hits, vec![(80, 2, 0, 40)]);
}

/// The record order (korg:5560 carry-forward): "one lob can produce
/// several records sharing the same firing gate, roster index and emitter.
/// Several launches can also land together when flight times differ.
/// Extend the canonical ordering to include launch tick and target
/// identity." Two lobs from one emitter, launched on different ticks, land
/// together on two units; the records come out by launch tick and then
/// target, whatever order they were stored in.
#[test]
fn records_are_ordered_by_launch_tick_and_target() {
    let orders = [[3u32, 5], [5, 3]];
    let mut seen_records = Vec::new();
    for launches in orders {
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            range_field(),
            vec![idle(1, light_mortar(), 1), idle(2, UnitChoice::Trooper, 2)],
            3,
        )
        .unwrap();
        run_to(&mut s, 9);
        let centre = Vec2::new(400.0, 300.0);
        place(&mut s, 2, 1, centre + Vec2::new(-10.0, 0.0));
        place(&mut s, 2, 0, centre + Vec2::new(10.0, 0.0));
        for t in launches {
            s.in_flight.push(LobShot {
                tick: t,
                lands_on: 10,
                gate: 1,
                roster_index: 0,
                emitter: 0,
                from: Vec2::new(1.0, 1.0),
                aim: centre,
                impact: centre,
                power: 1,
                blast_radius: 20.0,
            });
        }
        // Stored out of order on purpose; the landing does not care.
        run_to(&mut s, 10);
        let r: Vec<(u32, u32, usize)> = s
            .hits()
            .iter()
            .map(|h| (h.launch_tick, h.target_gate, h.target_roster_index))
            .collect();
        seen_records.push(r);
    }
    assert_eq!(
        seen_records[0],
        vec![(3, 2, 0), (3, 2, 1), (5, 2, 0), (5, 2, 1)]
    );
    assert_eq!(seen_records[0], seen_records[1]);
}

/// WI 5551: the lob "lands in step 5 of its landing tick and is resolved
/// against that tick's shared snapshot, so it can be dodged in step 4." A
/// lob aimed at a unit that then drives away for the 40-tick flight misses
/// it; one aimed at its standing teammate hits (scatter at 300 m is at most
/// 9 m, inside the 20 m blast).
#[test]
fn a_lob_can_be_dodged_during_its_flight() {
    let (one, _) = recorders(
        1,
        light_mortar(),
        1,
        |_, v| {
            if v.tick == 1 {
                vec![lob(415.0, 95.0)]
            } else if v.tick == 81 {
                vec![lob(415.0, 125.0)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let (two, _) = recorders(
        2,
        UnitChoice::Trooper,
        2,
        |_, _| Vec::new(),
        |k, v| if k == 0 && v.tick >= 2 { 2.0 } else { 0.0 },
    );
    let mut s = Segment::new_unvalidated(duel_rules(), range_field(), vec![one, two], 3).unwrap();
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(415.0, 95.0));
    place(&mut s, 2, 1, Vec2::new(415.0, 125.0));
    run_to(&mut s, 121);
    assert!(unit(&s, 2, 0).pos.dist(Vec2::new(415.0, 95.0)) > 40.0);
    let hits: Vec<(u32, usize)> = s
        .hits()
        .iter()
        .map(|h| (h.tick, h.target_roster_index))
        .collect();
    assert_eq!(hits, vec![(121, 1)]);
}

/// Fairness with lobs in flight (WI 5551: "a segment with lobs in flight
/// replays identically under every shuffle"). Two light mortars a side
/// shell each other's pads whenever ready, with friendly units near the
/// impact points, and the hash is compared with the entries swapped and
/// the engine's unit storage reversed, at a tick with lobs in the air.
#[test]
fn lobs_in_flight_replay_identically_under_every_shuffle() {
    fn shell(k: usize, v: &View) -> Vec<FireRequest> {
        let x = if v.me.pos.x < 300.0 { 415.0 } else { 115.0 };
        let y = if k == 0 { 95.0 } else { 125.0 };
        vec![lob(x, y)]
    }
    let run = |reverse_entries: bool, reverse_storage: bool| {
        let (one, _) = recorders(1, light_mortar(), 2, shell, still);
        let (two, _) = recorders(2, light_mortar(), 2, shell, still);
        let entries = if reverse_entries {
            vec![two, one]
        } else {
            vec![one, two]
        };
        let mut s = Segment::new_unvalidated(duel_rules(), range_field(), entries, 77).unwrap();
        run_to(&mut s, 0);
        if reverse_storage {
            s.units.reverse();
        }
        for (gate, k) in [(1, 0), (1, 1), (2, 0), (2, 1)] {
            energy_after_recharge(&mut s, gate, k, 100.0);
        }
        // Volleys on 0 and 80; the first landed on 40, the second is in
        // the air.
        run_to(&mut s, 100);
        assert_eq!(s.in_flight().len(), 4);
        assert!(s.hits().len() >= 4, "{}", s.hits().len());
        (s.state_hash(), s.hits().to_vec(), s.lobs().to_vec())
    };
    let base = run(false, false);
    for (e, st) in [(true, false), (false, true), (true, true)] {
        let other = run(e, st);
        assert_eq!(other.1, base.1);
        assert_eq!(other.2, base.2);
        assert_eq!(other.0, base.0);
    }
}
