//! Lobs in the segment (WI 5551): aim limits, flight, scatter, the blast
//! and its records, and fairness. Each test quotes the rule it checks.

use super::combat_tests::{index, run_to, unit};
use super::firing_tests::{energy_after_recharge, idle, lob, recorders, recorders_drawing, seen};
use super::tests::{duel_rules, hit};
use super::*;
use crate::config::MatchParams;
use crate::field::{Gate, Inward};
use crate::lob::{impact, scatter_draws};
use crate::reference::{heavy, light_mortar};
use crate::unit::UnitChoice;
use krobots_api::maths;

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
        launch_distance: 300.0,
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

/// One light mortar placed at `from` requests a lob at `aim` on tick 1:
/// the result, and the lob if one was launched.
fn request_from(from: Vec2, aim: Vec2) -> (FireResult, Option<LobShot>, u64) {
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
    run_to(&mut s, 0);
    place(&mut s, 1, 0, from);
    run_to(&mut s, 2);
    assert_eq!(unit(&s, 1, 0).pos, from);
    (
        seen(&log, 0, 2).results[0],
        s.lobs().first().copied(),
        s.seed,
    )
}

/// C2 (korg:5562), Astra's fixtures, and ref-8 §4.6 [council]: "In V0 lob
/// geometry, a spatial discrepancy of at most `1e-9 m` is treated as
/// equality when testing the field boundary, either limit of the emitter's
/// range, and the blast radius. [...] A distance within this tolerance of a
/// range limit is treated as that limit for acceptance and scatter." From
/// 10.2 to 130.2 computes as 119.99999999999999 and from 112.2 to 512.2 as
/// 400.00000000000006: both are accepted, at 120 and 400 for scatter. The
/// same aims 1 µm beyond the limit are refused.
#[test]
fn a_lob_range_limit_reached_by_rounding_is_the_limit() {
    let y = 300.0;
    let range = FireResult::Refused(Refusal::AimOutOfRange);
    for (from, to, limit, outward) in [(10.2, 130.2, 120.0, -1e-6), (112.2, 512.2, 400.0, 1e-6)] {
        let (from, aim) = (Vec2::new(from, y), Vec2::new(to, y));
        assert_ne!(from.dist(aim), limit, "the fixture rounds");
        let (r, l, seed) = request_from(from, aim);
        assert_eq!(r, FireResult::Fired, "{to}");
        let l = l.unwrap();
        assert_eq!(l.launch_distance, limit);
        let (u, v) = scatter_draws(seed, 1, unit_uid(TeamId(1), 0).0, 0);
        assert_eq!(l.impact, impact(aim, limit, 0.03, u, v));
        let beyond = Vec2::new(to + outward, y);
        assert_eq!(request_from(from, beyond).0, range, "{beyond:?}");
        // D3 (korg:5564): 0.5e-9 m past the limit, where the raw and the
        // canonical distance give different impacts: the canonical one is
        // used for scatter.
        let near = Vec2::new(to + outward * 0.5e-3, y);
        let (r, l, seed) = request_from(from, near);
        assert_eq!(r, FireResult::Fired, "{near:?}");
        let l = l.unwrap();
        assert_eq!(l.launch_distance, limit);
        let (u, v) = scatter_draws(seed, 1, unit_uid(TeamId(1), 0).0, 0);
        let raw = impact(near, from.dist(near), 0.03, u, v);
        let canonical = impact(near, limit, 0.03, u, v);
        assert_ne!(raw, canonical, "the fixture distinguishes them");
        assert_eq!(l.impact, canonical);
    }
}

/// D1 (korg:5564), Astra's L1 examples at y = 300: an aim 7.5e-10 m inside
/// the left edge is set to x = 0 before the range is measured (ref-8 §4.6
/// [council]: "Test the field boundary first. An aim coordinate within this
/// tolerance of a field boundary is set to that boundary. Calculate the
/// launch distance [...] to the resulting aim point."). From x =
/// 119.99999999925 that is 120 m less 7.5e-10: fired, at 120. From x =
/// 400.0000000015 it is 1.5e-9 m beyond 400: refused.
#[test]
fn an_aim_just_inside_the_field_edge_is_set_onto_it_before_the_range() {
    let aim = Vec2::new(0.000_000_000_75, 300.0);
    let (r, l, _) = request_from(Vec2::new(119.999_999_999_25, 300.0), aim);
    assert_eq!(r, FireResult::Fired);
    let l = l.unwrap();
    assert_eq!((l.aim, l.launch_distance), (Vec2::new(0.0, 300.0), 120.0));
    let (r, l, _) = request_from(Vec2::new(400.000_000_001_5, 300.0), aim);
    assert_eq!(r, FireResult::Refused(Refusal::AimOutOfRange));
    assert!(l.is_none());
}

/// C2, the field boundary on both axes: "Test the field boundary first. An
/// aim coordinate within this tolerance of a field boundary is set to that
/// boundary." An aim 1e-10 m outside each edge is accepted and moved onto
/// it; 1 µm outside is refused.
#[test]
fn a_lob_aim_within_the_tolerance_of_the_field_edge_is_on_it() {
    let off = FireResult::Refused(Refusal::AimOffField);
    // Each from a point 200 m inside the edge it aims at.
    let cases = [
        (
            Vec2::new(200.0, 300.0),
            Vec2::new(-1e-10, 300.0),
            Vec2::new(0.0, 300.0),
        ),
        (
            Vec2::new(800.0, 300.0),
            Vec2::new(1000.0 + 1e-10, 300.0),
            Vec2::new(1000.0, 300.0),
        ),
        (
            Vec2::new(500.0, 200.0),
            Vec2::new(500.0, -1e-10),
            Vec2::new(500.0, 0.0),
        ),
        (
            Vec2::new(500.0, 400.0),
            Vec2::new(500.0, 600.0 + 1e-10),
            Vec2::new(500.0, 600.0),
        ),
    ];
    for (from, aim, on) in cases {
        let (r, l, _) = request_from(from, aim);
        assert_eq!(r, FireResult::Fired, "{aim:?}");
        assert_eq!(l.unwrap().aim, on);
        // D1 (korg:5564): 1e-10 m inside the edge is set onto it too.
        let inside = on - (aim - on);
        let (r, l, _) = request_from(from, inside);
        assert_eq!(r, FireResult::Fired, "{inside:?}");
        assert_eq!(l.unwrap().aim, on, "{inside:?}");
        let out = on + (aim - on) * 1e4;
        assert_eq!(request_from(from, out).0, off, "{out:?}");
    }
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
    assert_eq!(s.hits().len(), 2); // C2: "A unit whose centre is within this tolerance of the blast
                                   // boundary is inside the blast." 12.2 to 32.2 computes as
                                   // 20.000000000000004; 1 µm farther is outside.
    place(&mut s, 2, 1, Vec2::new(32.2, 500.0));
    place(&mut s, 2, 0, Vec2::new(212.2 + 20.000_001, 500.0));
    assert!(Vec2::new(12.2, 500.0).dist(Vec2::new(32.2, 500.0)) > 20.0);
    land(&mut s, 3, (1, 0, 0), Vec2::new(12.2, 500.0));
    land(&mut s, 3, (1, 0, 1), Vec2::new(212.2, 500.0));
    run_to(&mut s, 3);
    let late: Vec<(u32, usize)> = s
        .hits()
        .iter()
        .filter(|h| h.tick == 3)
        .map(|h| (h.target_gate, h.target_roster_index))
        .collect();
    assert_eq!(late, vec![(2, 1)]);
}

/// Ruleset §5.2: "**Lobs do friendly fire.**" "The blast tags every unit
/// whose centre is inside the radius, whatever cover stands between." The
/// shooter itself is no exception (WI 5551: "including friendly units and
/// the shooter itself"). One lob makes one record per unit it hits, by
/// target gate and roster position; a stunned unit in grace is in the blast
/// and takes no valid hit (ruleset §4 v9: "a lob blast during grace
/// produces no valid hit"); a protected unit and a disabled marker are not
/// in it. Checkpoint 2 review F4: "A protected unit inside a lob blast
/// generates no hit record and contributes nothing to the hit tally. An
/// invalid lob hit is a hit on a stunned unit inside grace." So the tally
/// shows exactly one invalid lob hit.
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
    let m = s.metrics();
    assert_eq!(m.teams[&1].lob_invalid_hits, 1);
    assert_eq!(m.teams[&1].lob_valid_hits, 2);
    assert_eq!(m.units[&(1, 0)].lob_invalid_hits, 1);
    assert_eq!(m.units[&(1, 1)].hits_received, 0, "protected: no record");
}

/// Rules whose deployment protection has already run out on tick 0.
fn no_grace() -> MatchParams {
    let mut p = Rules::ref9().params;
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
                launch_distance: 300.0,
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

/// C4 (korg:5562): the lob "lands in step 5 of its landing tick and is
/// resolved against that tick's shared snapshot, so it can be dodged in
/// step 4" — on the landing tick itself. A target 19.95 m from the impact
/// before step 4, driving 1 m outward during it, is not hit; one 20.05 m
/// away driving inward is.
#[test]
fn a_lob_is_dodged_or_met_by_movement_on_its_landing_tick() {
    let impact_at = Vec2::new(500.0, 300.0);
    // Gate 2's Troopers face west, so they drive toward −x.
    for (start, hit_expected) in [(-19.95, false), (20.05, true)] {
        let (two, _) = recorders(2, UnitChoice::Trooper, 1, |_, _| Vec::new(), |_, _| 1.0);
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            range_field(),
            vec![idle(1, light_mortar(), 1), two],
            3,
        )
        .unwrap();
        run_to(&mut s, 0);
        let i = index(&s, 2, 0);
        let b = &mut s.units[i].body;
        b.pos = impact_at + Vec2::new(start, 0.0);
        b.speed = 1.0;
        b.velocity = Vec2::from_heading(b.heading) * 1.0;
        assert!(b.pos.dist(impact_at) > 19.9 && b.pos.dist(impact_at) < 20.1);
        land(&mut s, 1, (1, 0, 0), impact_at);
        run_to(&mut s, 1);
        let after = unit(&s, 2, 0).pos.dist(impact_at);
        assert!(
            (after - 20.0).abs() > 0.5,
            "it moved on the landing tick: {after}"
        );
        assert_eq!(
            !s.hits().is_empty(),
            hit_expected,
            "start {start}, after {after}"
        );
    }
}

/// C5 (korg:5562): a beam and a landing lob from different teams, each
/// lethal alone, meet one unit on the same tick. Ruleset §10.1: every shot
/// this tick is resolved against the same state, and step 6 adds a unit's
/// hits up. An active target at 2 IP takes two valid records, one of each
/// weapon, power 2 each, both starting `Active`, and one stun with two
/// valid hits, no disable. A stunned target just out of grace takes two
/// valid finishing records and one disable. Every order of teams and units
/// gives the same result.
#[test]
fn a_beam_and_a_lob_land_together_on_one_unit() {
    let field = || {
        let mut f = range_field();
        f.gates.push(Gate::with_cell_pads(
            3,
            Rect::from_corners(Vec2::new(700.0, 80.0), Vec2::new(730.0, 140.0)),
            Inward::MinusX,
            30.0,
        ));
        f
    };
    let target = Vec2::new(300.0, 300.0);
    let p = crate::catalogue::BeamAccuracy::ref9().chance(8.0, 42.0, 220.0, 0.0);
    // `on`: the tick both land; `pre`: the scripted hits that set the
    // target up (to 2 IP, or stunned on tick 1).
    let make = |seed: u64, on: u32, pre: ScriptedHit, rev_e: bool, rev_s: bool| {
        let (three, _) = recorders(
            3,
            UnitChoice::Trooper,
            1,
            move |_, v| {
                if v.tick == on {
                    vec![super::combat_tests::beam(0, 0.0)]
                } else {
                    Vec::new()
                }
            },
            still,
        );
        let mut entries = vec![
            idle(1, light_mortar(), 1),
            idle(2, UnitChoice::Trooper, 1),
            three,
        ];
        if rev_e {
            entries.reverse();
        }
        let mut s = Segment::new_unvalidated(duel_rules(), field(), entries, seed).unwrap();
        s.script_hits([pre]);
        run_to(&mut s, 0);
        if rev_s {
            s.units.reverse();
        }
        place(&mut s, 2, 0, target);
        place(&mut s, 3, 0, target - Vec2::new(50.0, 0.0));
        land(&mut s, on, (1, 0, 0), target);
        s
    };
    let cases = [
        (2, hit(1, 2, 0, 4), Life::Active, Change::Stunned),
        (
            61,
            hit(1, 2, 0, 6),
            Life::Stunned { since: 1 },
            Change::Disabled { from_active: false },
        ),
    ];
    for (on, pre, life, change) in cases {
        let seed = (0..400u64)
            .find(|&seed| {
                let s = make(seed, on, pre, false, false);
                super::combat_tests::draw(&s, on, 3, 0, 0) < p
            })
            .expect("a seed whose beam hits");
        let mut results = Vec::new();
        for (rev_e, rev_s) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut s = make(seed, on, pre, rev_e, rev_s);
            run_to(&mut s, on);
            let recs: Vec<(u32, Weapon, u32, bool, Life)> = s
                .hits()
                .iter()
                .map(|h| (h.firer_gate, h.weapon, h.power, h.valid, h.target_life))
                .collect();
            assert_eq!(
                recs,
                vec![
                    (1, Weapon::Lob, 2, true, life),
                    (3, Weapon::Beam, 2, true, life)
                ],
                "tick {on}"
            );
            let now: Vec<(Change, u32)> = s
                .events()
                .iter()
                .filter(|e| e.tick == on)
                .map(|e| (e.change, e.valid_hits))
                .collect();
            assert_eq!(now, vec![(change, 2)], "tick {on}");
            results.push((s.state_hash(), s.hits().to_vec(), s.events().to_vec()));
        }
        assert!(results.iter().all(|r| *r == results[0]), "tick {on}");
    }
}

/// A design carrying an L2 howitzer: L chassis, D1, P2, L2.
fn howitzer() -> UnitChoice {
    use crate::catalogue::Chassis;
    use crate::catalogue::ComponentId::{D1, L2, P2};
    use crate::unit::{CustomDesign, Part};
    UnitChoice::Custom(CustomDesign::new(
        "Howitzer",
        Chassis::L,
        vec![Part::new(D1), Part::new(P2), Part::new(L2)],
    ))
}

/// C6.1 (korg:5562): a real L2 launch. ref-8 §4.6: L2 power 3, 200 to
/// 600 m, flight 60, blast 28, cooldown 120, energy 70. Launched on tick 10
/// at a stationary enemy exactly 600 m away, it lands on 70, the emitter is
/// ready on 130, and its scatter (at most 18 m) keeps the target inside
/// the 28 m blast.
#[test]
fn a_howitzer_shell_flies_sixty_ticks_and_hits_for_three() {
    let (one, log) = recorders(
        1,
        howitzer(),
        1,
        |_, v| {
            if v.tick == 10 || v.tick == 129 || v.tick == 130 {
                vec![lob(715.0, 95.0)]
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
    run_to(&mut s, 0);
    place(&mut s, 2, 0, Vec2::new(715.0, 95.0));
    run_to(&mut s, 9);
    let before = unit(&s, 1, 0).energy;
    run_to(&mut s, 10);
    let spec = spec_of_unit(&s.teams, &s.units[index(&s, 1, 0)]);
    let charged = maths::min(before + spec.recharge, spec.energy_capacity);
    assert!((unit(&s, 1, 0).energy - (charged - 70.0)).abs() < 1e-9);
    let l = s.lobs()[0];
    assert_eq!(
        (
            l.tick,
            l.lands_on,
            l.launch_distance,
            l.power,
            l.blast_radius
        ),
        (10, 70, 600.0, 3, 28.0)
    );
    assert!(l.impact.dist(l.aim) <= 18.0 + 1e-9);
    assert_eq!(s.units[index(&s, 1, 0)].ready_on, vec![130]);
    run_to(&mut s, 69);
    assert!(s.hits().is_empty());
    run_to(&mut s, 70);
    let h: Vec<(u32, u32, Weapon, u32, bool)> = s
        .hits()
        .iter()
        .map(|h| (h.tick, h.launch_tick, h.weapon, h.power, h.valid))
        .collect();
    assert_eq!(h, vec![(70, 10, Weapon::Lob, 3, true)]);
    run_to(&mut s, 131);
    assert_eq!(
        seen(&log, 0, 130).results,
        vec![FireResult::Refused(Refusal::NotReady)]
    );
    assert_eq!(seen(&log, 0, 131).results, vec![FireResult::Fired]);
}

/// C6.2: an eligible teammate, unprotected and active, is tagged by its own
/// side's lob (ruleset §5.2: "Lobs do friendly fire"), and the hit is
/// valid.
#[test]
fn a_lob_tags_an_unprotected_teammate() {
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        range_field(),
        vec![idle(1, light_mortar(), 2), idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    run_to(&mut s, 0);
    assert!(!unit(&s, 1, 1).protected);
    place(&mut s, 1, 1, Vec2::new(500.0, 300.0));
    land(&mut s, 1, (1, 0, 0), Vec2::new(510.0, 300.0));
    run_to(&mut s, 1);
    let h: Vec<(u32, usize, u32, usize, bool)> = s
        .hits()
        .iter()
        .map(|h| {
            (
                h.firer_gate,
                h.firer_roster_index,
                h.target_gate,
                h.target_roster_index,
                h.valid,
            )
        })
        .collect();
    assert_eq!(h, vec![(1, 0, 1, 1, true)]);
}

/// C6.3: "The lob lands even if its shooter is stunned or disabled
/// meanwhile" (ruleset §5.2), the disabled case. With a 10-tick reboot
/// (grace 4), the shooter is stunned on 2 and disabled on 10; its lob from
/// tick 1 still lands on 41.
#[test]
fn a_lob_outlives_its_disabled_firer() {
    let mut rules = duel_rules();
    rules.params.reboot_ticks = 10;
    let (one, _) = recorders(
        1,
        light_mortar(),
        1,
        |_, v| {
            if v.tick == 1 {
                vec![lob(415.0, 95.0)]
            } else {
                Vec::new()
            }
        },
        still,
    );
    let mut s = Segment::new_unvalidated(
        rules,
        range_field(),
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    s.script_hits([hit(2, 1, 0, 20), hit(10, 1, 0, 1)]);
    run_to(&mut s, 40);
    assert!(matches!(unit(&s, 1, 0).life, Life::Disabled { since: 10 }));
    assert!(s.hits().is_empty());
    run_to(&mut s, 41);
    let h: Vec<(u32, u32, usize, bool)> = s
        .hits()
        .iter()
        .map(|h| (h.tick, h.firer_gate, h.target_roster_index, h.valid))
        .collect();
    assert_eq!(h, vec![(41, 1, 0, true)]);
}

/// C6.4: a real launch at the field's top edge that scatters outward lands
/// off the field, unclamped (ref-8 §4.6: "It is not clamped or redrawn;
/// the blast tags whatever units it covers"), and its blast reaches a unit
/// on the field. Seeds are tried until the scatter points outward.
#[test]
fn a_real_lob_scattering_off_the_field_still_tags_the_field() {
    let make = |seed| {
        let (one, _) = recorders(
            1,
            light_mortar(),
            1,
            |_, v| {
                if v.tick == 1 {
                    vec![lob(415.0, 0.0)]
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
            seed,
        )
        .unwrap();
        run_to(&mut s, 1);
        s
    };
    let mut s = (0..200u64)
        .map(make)
        .find(|s| s.lobs()[0].impact.y < -1.0)
        .expect("a seed scattering outward");
    let l = s.lobs()[0];
    assert_eq!(l.aim, Vec2::new(415.0, 0.0));
    let on_field = Vec2::new(l.impact.x, l.impact.y + 15.0);
    assert!(on_field.y > 0.0);
    place(&mut s, 2, 0, on_field);
    run_to(&mut s, 41);
    assert_eq!(s.in_flight().len(), 0);
    assert!(s.lobs()[0].impact.y < -1.0);
    let h: Vec<(u32, u32, bool)> = s
        .hits()
        .iter()
        .map(|h| (h.tick, h.target_gate, h.valid))
        .collect();
    assert_eq!(h, vec![(41, 2, true)]);
}

/// C6.5, Astra's tick-limit regression: the segment's ticks run 0 to 5999
/// and there is no extra tick to empty the air. An L1 launched on 5959
/// lands on 5999 and resolves; one launched on 5960 would land on 6000 and
/// stays in flight at the end with no hit.
#[test]
fn a_lob_due_after_the_last_tick_never_lands() {
    let (one, _) = recorders(
        1,
        light_mortar(),
        2,
        |k, v| {
            if (k == 0 && v.tick == 5959) || (k == 1 && v.tick == 5960) {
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
        vec![one, idle(2, UnitChoice::Trooper, 1)],
        3,
    )
    .unwrap();
    s.run_to_end();
    assert_eq!(s.tick(), 6000);
    let h: Vec<(u32, u32, usize)> = s
        .hits()
        .iter()
        .map(|h| (h.tick, h.launch_tick, h.firer_roster_index))
        .collect();
    assert_eq!(h, vec![(5999, 5959, 0)]);
    let air: Vec<(u32, u32)> = s.in_flight().iter().map(|l| (l.tick, l.lands_on)).collect();
    assert_eq!(air, vec![(5960, 6000)]);
}

/// ref-10 §9.6, T20 [council]: "The optional targeting annotation on a lob
/// request is a team-local enemy contact identity. For an accepted launch,
/// look it up in the firing team's step-2 picture for that tick. Record
/// whether the contact exists, whether its last observation was this tick
/// and whether its last observed velocity was zero. [...] Record an
/// unknown supplied identity separately from an omitted annotation." And
/// "The annotation has no effect on request validation, firing results,
/// random draws, impact, scoring, observations or coach orders."
#[test]
fn a_lobs_targeting_annotation_is_recorded_and_changes_nothing() {
    use crate::catalogue::{Chassis, ComponentId::*, Mount};
    use crate::unit::{CustomDesign, Part};
    // A mortar that can see 260 m ahead, and the enemy 200 m away.
    let spotter = || {
        UnitChoice::Custom(CustomDesign::new(
            "Spotter mortar",
            Chassis::M,
            vec![
                Part::new(D1),
                Part::new(P1),
                Part::new(L1),
                Part::sensor(S2, Mount::Front),
            ],
        ))
    };
    let mut field = range_field();
    field.gates[1] = Gate::with_cell_pads(
        2,
        Rect::from_corners(Vec2::new(300.0, 80.0), Vec2::new(330.0, 140.0)),
        Inward::MinusX,
        30.0,
    );
    let play = |annotate: bool| {
        let (one, _) = recorders(
            1,
            spotter(),
            2,
            move |k, v| {
                let aim = |p: Vec2, target| FireRequest {
                    target: if annotate { target } else { None },
                    ..lob(p.x, p.y)
                };
                match (v.tick, k) {
                    (1, 0) => vec![lob(315.0, 95.0)],
                    (1, 1) => vec![aim(Vec2::new(315.0, 125.0), Some(ContactId(77)))],
                    (90, 0) => v
                        .picture
                        .contacts
                        .first()
                        .map(|o| aim(o.pos, Some(o.contact)))
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                }
            },
            still,
        );
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            field.clone(),
            vec![one, idle(2, UnitChoice::Trooper, 2)],
            3,
        )
        .unwrap();
        // Tick 90 played (L1's cooldown is 80): the picture is the one its
        // controllers had.
        run_to(&mut s, 90);
        let contacts = s.picture(1).unwrap().contacts.clone();
        (s, contacts)
    };
    let (s, at_90) = play(true);
    let source = |k: usize, tick: u32| Source {
        gate: 1,
        roster_index: k,
        emitter: 0,
        launch_tick: tick,
        weapon: Weapon::Lob,
    };
    let notes = &s.metrics().annotations;
    assert_eq!(notes[&source(0, 1)], Annotation::Omitted);
    assert_eq!(notes[&source(1, 1)], Annotation::Unknown(ContactId(77)));
    let o = at_90.first().expect("the mortar's team sees the enemy");
    assert_eq!(
        notes[&source(0, 90)],
        Annotation::Known {
            contact: o.contact,
            current: o.tick == 90,
            still: o.velocity == Vec2::default(),
        }
    );
    // Without the annotations the play is the same: only the records and
    // the hash that covers them differ.
    let (plain, _) = play(false);
    assert_eq!(plain.lobs(), s.lobs());
    assert_eq!(plain.hits(), s.hits());
    assert_eq!(plain.units(), s.units());
    assert_eq!(plain.scores(), s.scores());
    assert_eq!(plain.metrics().aim, s.metrics().aim);
    assert!(plain
        .metrics()
        .annotations
        .values()
        .all(|a| *a == Annotation::Omitted));
    assert_ne!(plain.state_hash(), s.state_hash());
}

/// Astra, sprint 006 checkpoint 2, J7 "Extra draws" (ref-10 §6, T13: "One
/// controller consumes 1,000 additional draws and returns identical
/// commands. Every other program's draws and every corresponding combat
/// and scatter draw remain unchanged."): two light mortars land accepted
/// lobs among the enemy, and one of them draws 1,000 more numbers on every
/// call. The lobs' scatter, flight, impact and blast results are the same.
#[test]
fn extra_team_draws_change_no_lob() {
    let play = |extra: u64| {
        let (one, _) = recorders_drawing(
            1,
            light_mortar(),
            2,
            |k, v| {
                if v.tick == 1 {
                    vec![lob(415.0, if k == 0 { 95.0 } else { 125.0 })]
                } else {
                    Vec::new()
                }
            },
            still,
            move |k| if k == 0 { extra } else { 1 },
        );
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            range_field(),
            vec![one, idle(2, UnitChoice::Trooper, 2)],
            9,
        )
        .unwrap();
        run_to(&mut s, 60);
        s
    };
    let plain = play(0);
    let busy = play(1000);
    assert_eq!(plain.lobs().len(), 2, "both launches accepted");
    assert!(plain.in_flight().is_empty(), "both landed");
    assert!(!plain.hits().is_empty(), "the blasts reach the enemy");
    assert_eq!(plain.lobs(), busy.lobs(), "scatter, flight and impact");
    assert_eq!(plain.hits(), busy.hits());
    assert_eq!(plain.units(), busy.units());
    assert_eq!(plain.scores(), busy.scores());
    assert_eq!(plain.scoring_record(), busy.scoring_record());
    let others = |s: &Segment| -> Vec<_> {
        s.draws()
            .into_iter()
            .filter(|d| d.role != crate::random::Role::Controller(0))
            .collect()
    };
    assert!(!others(&plain).is_empty());
    assert_eq!(others(&plain), others(&busy));
    assert_eq!(
        busy.draws().len() - plain.draws().len(),
        61 * 1000,
        "a thousand more on each of ticks 0 to 60"
    );
    assert_ne!(plain.state_hash(), busy.state_hash());
}

/// Ref-10 §9.6 [council] (sprint 006 checkpoint 2, T20): "An annotation
/// supplied with a beam request is ignored and produces no fault or
/// targeting record." And T20 [council]: the annotation is looked up "for
/// an accepted launch", so a refused launch records nothing either. Both
/// leave the whole state, hash included, as it is without them.
#[test]
fn annotations_on_beams_and_refused_launches_are_ignored() {
    let play = |annotate: bool| {
        let target = annotate.then_some(ContactId(4));
        let (beams, _) = recorders(
            1,
            UnitChoice::Trooper,
            1,
            move |_, v| {
                if v.tick == 1 {
                    vec![FireRequest {
                        target,
                        ..FireRequest::beam(0, 0.0)
                    }]
                } else {
                    Vec::new()
                }
            },
            still,
        );
        let (mortars, log) = recorders(
            2,
            light_mortar(),
            1,
            move |_, v| {
                if v.tick == 1 {
                    // Beyond the mortar's reach: refused.
                    vec![FireRequest {
                        target,
                        ..lob(990.0, 95.0)
                    }]
                } else {
                    Vec::new()
                }
            },
            still,
        );
        let mut s =
            Segment::new_unvalidated(duel_rules(), range_field(), vec![beams, mortars], 9).unwrap();
        run_to(&mut s, 3);
        (s, log)
    };
    let (plain, _) = play(false);
    let (noted, log) = play(true);
    assert!(matches!(
        seen(&log, 0, 2).results[..],
        [FireResult::Refused(_)]
    ));
    assert_eq!(noted.shots().len(), 1, "the beam fired");
    assert!(noted.lobs().is_empty());
    assert!(noted.metrics().annotations.is_empty());
    assert_eq!(noted.metrics().teams, plain.metrics().teams);
    assert_eq!(noted.state_hash(), plain.state_hash());
}

/// T20 with a stale moving contact: the enemy backs out of the mortar's
/// sight, and a lob annotated with its contact records that the contact
/// exists, was not seen this tick and was last seen moving.
#[test]
fn an_annotation_naming_a_stale_moving_contact_records_it_so() {
    use crate::catalogue::{Chassis, ComponentId::*, Mount};
    use crate::unit::{CustomDesign, Part};
    // A mortar that can see 260 m ahead; the enemy starts 200 m away.
    let spotter = UnitChoice::Custom(CustomDesign::new(
        "Spotter mortar",
        Chassis::M,
        vec![
            Part::new(D1),
            Part::new(P1),
            Part::new(L1),
            Part::sensor(S2, Mount::Front),
        ],
    ));
    let (one, _) = recorders(
        1,
        spotter,
        1,
        |_, v| {
            if v.tick == 90 {
                v.picture
                    .contacts
                    .first()
                    .map(|o| FireRequest {
                        target: Some(o.contact),
                        ..lob(o.pos.x, o.pos.y)
                    })
                    .into_iter()
                    .collect()
            } else {
                Vec::new()
            }
        },
        still,
    );
    // The enemy reverses away from the mortar, out of its sensor's reach.
    let (two, _) = recorders(2, UnitChoice::Trooper, 1, |_, _| Vec::new(), |_, _| -99.0);
    let mut field = range_field();
    field.gates[1] = Gate::with_cell_pads(
        2,
        Rect::from_corners(Vec2::new(300.0, 80.0), Vec2::new(330.0, 140.0)),
        Inward::MinusX,
        30.0,
    );
    let mut s = Segment::new_unvalidated(duel_rules(), field, vec![one, two], 3).unwrap();
    run_to(&mut s, 90);
    let o = s
        .picture(1)
        .unwrap()
        .contacts
        .first()
        .cloned()
        .expect("seen once");
    assert!(o.tick < 90, "stale on tick 90: last seen {}", o.tick);
    assert_ne!(o.velocity, Vec2::default(), "last seen moving");
    let source = Source {
        gate: 1,
        roster_index: 0,
        emitter: 0,
        launch_tick: 90,
        weapon: Weapon::Lob,
    };
    assert_eq!(
        s.metrics().annotations[&source],
        Annotation::Known {
            contact: o.contact,
            current: false,
            still: false,
        }
    );
}
