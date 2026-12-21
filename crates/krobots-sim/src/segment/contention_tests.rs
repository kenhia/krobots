//! Armed contention (ruleset v12 §3.1, §9.6 [agreed]; ref-11 §2.1, §9.5;
//! korg work item 5600) and the regression cases of Astra's review
//! (`sprints/planning/scout-controller/reviews/ken-notes-1-astra.md`,
//! "Regression tests for B"). Each test names the wrong implementation it
//! would catch.

use super::combat_tests::run_to;
use super::scoring_tests::{
    arena, assert_record_reproduces_scores, assert_units_reconcile, holds, lob_at, place, pos,
    score, side, spec, twin_mortar, Calls,
};
use super::tests::{duel_rules, hit, no_protection};
use super::*;
use crate::reference::{minimum_armed, minimum_unit};
use crate::sensing::UnitState;
use crate::unit::UnitChoice;
use num_traits::Zero;

/// A diagnostic two-team segment on the (deliberately invalid) test arena.
fn diagnostic(
    rules: Rules,
    one: Vec<(usize, UnitChoice)>,
    two: Vec<(usize, UnitChoice)>,
) -> Segment {
    let log = Calls::default();
    Segment::diagnostic_unvalidated(
        rules,
        arena(),
        vec![side(1, one, holds, &log), side(2, two, holds, &log)],
        4,
    )
    .unwrap()
}

fn play_out(s: &mut Segment) {
    while !s.finished() {
        s.step();
    }
}

/// Astra: "A waiting armed unit and a waiting unarmed unit produce
/// different contention outcomes." Gate 1 deploys an unarmed Minimum unit
/// on tick 0 and its second roster position on tick 2 (`k ×` the 2-tick
/// deployment interval). With a Minimum armed waiting there, gate 1 is in
/// contention on tick 0 and stays so; with a Minimum unit waiting there, it
/// is out on tick 0, firing closes and the segment ends after tick 0. Both
/// runs take the same (diagnostic) path, so only the waiting design
/// differs.
///
/// Catches: the v10 rule (any waiting roster position keeps a team in), and
/// a `contenders()` that looks only at deployed units (the armed variant
/// would be out on tick 0).
#[test]
fn a_waiting_armed_unit_keeps_contention_and_a_waiting_unarmed_one_does_not() {
    let rules = no_protection();
    assert_eq!(rules.params.deployment_interval, 2);
    let mut armed = diagnostic(
        rules.clone(),
        vec![(1, minimum_unit()), (1, minimum_armed())],
        vec![(1, minimum_armed())],
    );
    run_to(&mut armed, 0);
    assert_eq!(armed.units().iter().filter(|u| u.gate == 1).count(), 1);
    assert_eq!(armed.contenders(), vec![1, 2], "the waiting armed unit");
    assert_eq!(armed.firing_closed(), None);
    run_to(&mut armed, 2);
    assert_eq!(armed.units().iter().filter(|u| u.gate == 1).count(), 2);
    assert_eq!(armed.contenders(), vec![1, 2], "now deployed and active");
    assert_eq!(armed.metrics().teams[&1].eliminated_on, None);

    let mut unarmed = diagnostic(
        rules,
        vec![(1, minimum_unit()), (1, minimum_unit())],
        vec![(1, minimum_armed())],
    );
    unarmed.step();
    assert_eq!(unarmed.contenders(), vec![2], "the waiting unarmed unit");
    assert_eq!(unarmed.metrics().teams[&1].eliminated_on, Some(0));
    assert_eq!(unarmed.firing_closed(), Some(0));
    assert!(unarmed.finished());
    assert_eq!(unarmed.tick(), 1);
}

/// Astra: "A protected armed unit counts. A protected scout does not."
/// ref-11 §2.1 [agreed]: "A protected armed unit also keeps its team in
/// contention under ruleset §9.6. A protected unarmed unit does not."
/// With deployment protection on, each gate-1 unit is protected through
/// tick 0's step 7.
///
/// Catches: excluding protected units (the armed variant would be out), and
/// counting any active unit (the scout variant would be in).
#[test]
fn a_protected_armed_unit_counts_and_a_protected_scout_does_not() {
    let rules = duel_rules_with_protection();
    for (design, in_contention) in [(minimum_armed(), true), (UnitChoice::Scout, false)] {
        let mut s = diagnostic(rules.clone(), vec![(1, design)], vec![(1, minimum_armed())]);
        s.step();
        let me = s.units().into_iter().find(|u| u.gate == 1).unwrap();
        assert!(me.protected && matches!(me.life, Life::Active));
        let want = if in_contention { vec![1, 2] } else { vec![2] };
        assert_eq!(s.contenders(), want, "{in_contention}");
        assert_eq!(s.firing_closed().is_some(), !in_contention);
    }
}

/// Every unit deploying on tick 0, with ref-9's 60-tick deployment
/// protection.
fn duel_rules_with_protection() -> Rules {
    let mut rules = Rules::ref9();
    rules.params.deployment_interval = 0;
    assert_eq!(rules.params.protection_ticks, 60);
    rules
}

/// Astra: "An armed unit stunned beyond the tick limit counts. An unarmed
/// one does not." Ruleset v12 §9.6: "A scheduled reboot counts even when
/// its return tick is beyond the segment limit." A 100-tick segment; a stun
/// on tick 5 returns on 155. Gate 1 holds a Minimum armed (0) and a Minimum
/// unit (1).
///
/// - Its armed unit stunned on 5: gate 1 stays in contention to the limit.
/// - Both stunned on 5 and the armed one finished on 65, the first tick
///   after its 60-tick grace: from 65 gate 1 has only a stunned unarmed unit,
///   is out, and firing closes.
///
/// Catches: a rule requiring the reboot to fall within the limit (the
/// first variant would leave), and counting any stunned unit (the second
/// would stay).
#[test]
fn an_armed_unit_stunned_beyond_the_limit_counts_and_an_unarmed_one_does_not() {
    let make = || {
        let mut rules = duel_rules();
        rules.params.segment_ticks = 100;
        let log = Calls::default();
        Segment::new_unvalidated(
            rules,
            arena(),
            vec![
                side(
                    1,
                    vec![(1, minimum_armed()), (1, minimum_unit())],
                    holds,
                    &log,
                ),
                side(2, vec![(1, minimum_armed())], holds, &log),
            ],
            4,
        )
        .unwrap()
    };
    let mut armed = make();
    armed.script_hits([hit(5, 1, 0, 99)]);
    play_out(&mut armed);
    assert!(matches!(armed.units()[0].life, Life::Stunned { since: 5 }));
    let ending = armed.ending().unwrap();
    assert_eq!(
        (ending.reason, ending.last_tick, ending.contenders.clone()),
        (EndReason::TickLimit, 99, vec![1, 2])
    );
    assert_eq!(armed.firing_closed(), None);

    let mut unarmed = make();
    unarmed.script_hits([hit(5, 1, 0, 99), hit(5, 1, 1, 99), hit(65, 1, 0, 1)]);
    run_to(&mut unarmed, 64);
    assert_eq!(unarmed.contenders(), vec![1, 2], "the armed unit stunned");
    unarmed.step();
    let by_k = |k: usize| {
        unarmed
            .units()
            .into_iter()
            .find(|u| u.gate == 1 && u.roster_index == k)
            .unwrap()
            .life
    };
    assert!(matches!(by_k(0), Life::Disabled { since: 65 }));
    assert!(matches!(by_k(1), Life::Stunned { since: 5 }));
    assert_eq!(unarmed.contenders(), vec![2]);
    assert_eq!(unarmed.firing_closed(), Some(65));
    assert_eq!(unarmed.metrics().teams[&1].eliminated_on, Some(65));
    assert_eq!(unarmed.ending().unwrap().last_tick, 65);
}

/// Astra: "Two teams simultaneously lose their last weapons while retaining
/// active scouts." Each team is a Minimum armed and an XS spec scout; both
/// armed units are stunned on 5 and finished on 65. On 65 neither team is
/// in contention though both scouts are active, firing closes, the segment
/// ends after 65 with no contender and no bonus, and both teams are
/// eliminated on 65. The same with the teams listed the other way round.
///
/// Catches: counting active unarmed units (the segment would run to the
/// limit), and an order-dependent elimination (one team out before the
/// other).
#[test]
fn two_teams_lose_their_last_weapons_together_while_their_scouts_live() {
    let mut endings = Vec::new();
    for reversed in [false, true] {
        let log = Calls::default();
        let mut entries = vec![
            side(
                1,
                vec![(1, minimum_armed()), (1, UnitChoice::Scout)],
                holds,
                &log,
            ),
            side(
                2,
                vec![(1, minimum_armed()), (1, UnitChoice::Scout)],
                holds,
                &log,
            ),
        ];
        if reversed {
            entries.reverse();
        }
        let mut s = Segment::new_unvalidated(duel_rules(), arena(), entries, 4).unwrap();
        s.script_hits([
            hit(5, 1, 0, 99),
            hit(5, 2, 0, 99),
            hit(65, 1, 0, 1),
            hit(65, 2, 0, 1),
        ]);
        play_out(&mut s);
        let scouts: Vec<_> = s
            .units()
            .into_iter()
            .filter(|u| u.roster_index == 1)
            .collect();
        assert_eq!(scouts.len(), 2);
        assert!(scouts.iter().all(|u| matches!(u.life, Life::Active)));
        let ending = s.ending().unwrap().clone();
        assert_eq!(ending.reason, EndReason::FiringClosed);
        assert_eq!(ending.last_tick, 65);
        assert!(ending.contenders.is_empty());
        assert_eq!(ending.bonus, None);
        assert_eq!(s.firing_closed(), Some(65));
        let m = s.metrics();
        assert_eq!(m.teams[&1].eliminated_on, Some(65));
        assert_eq!(m.teams[&2].eliminated_on, Some(65));
        assert_eq!(m.first_elimination, Some(65));
        endings.push((ending, s.state_hash()));
    }
    assert_eq!(endings[0], endings[1]);
}

/// Astra: "Two armed teams instructed never to fire remain in contention to
/// the limit." This replaces the v10 fixture "Two unarmed teams remain:
/// Play to limit, no bonus", which ruleset v12 reverses. Ruleset v12 §9.6:
/// "Whether it is ready, has sufficient energy, has a legal target or
/// intends to fire does not affect this classification."
///
/// Gate 1's weapons are also made unavailable for the whole segment: after
/// tick 0 every emitter of its units is not ready until long after the
/// limit and their energy is emptied, so no gate-1 unit could fire on any
/// tick (D4 of the checkpoint 1 review).
///
/// Catches: a classification by intent or shots fired, and one by
/// readiness or energy (gate 1 would leave on tick 1 and firing would
/// close).
#[test]
fn two_armed_teams_that_never_fire_contend_to_the_limit() {
    let log = Calls::default();
    let mut rules = duel_rules();
    rules.params.segment_ticks = 30;
    let mut s = Segment::new_unvalidated(
        rules,
        arena(),
        vec![
            side(1, vec![(2, minimum_armed())], holds, &log),
            side(2, vec![(1, minimum_armed())], holds, &log),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    for u in s.units.iter_mut().filter(|u| u.team == TeamId(1)) {
        u.ready_on.iter_mut().for_each(|r| *r = 1_000_000);
        u.body.energy = 0.0;
    }
    while !s.finished() {
        assert_eq!(s.contenders(), vec![1, 2], "tick {}", s.tick());
        for u in s.units.iter_mut().filter(|u| u.team == TeamId(1)) {
            u.body.energy = 0.0;
        }
        s.step();
    }
    assert!(s.lobs().is_empty() && s.shots().is_empty(), "nobody fired");
    let ending = s.ending().unwrap();
    assert_eq!(
        (ending.reason, ending.last_tick, ending.contenders.clone()),
        (EndReason::TickLimit, 29, vec![1, 2])
    );
    assert_eq!(ending.bonus, None);
    assert_eq!(s.firing_closed(), None);
    assert_eq!(s.metrics().first_elimination, None);
    assert_eq!(s.metrics().last_score_change, None);
    assert!(s.metrics().eliminations.is_empty());
    assert!(s.scores().iter().all(|x| x.raw().is_zero()));
    assert!(s.scored(), "a competitive segment");
    assert_units_reconcile(&s);
}

/// Astra: "Diagnostic zero- and one-contender starts finish correctly."
/// Ruleset v12 §9.6 [agreed]: "A segment may start with fewer than two
/// teams in contention (a diagnostic run). It follows the ordinary tick
/// sequence: contention is evaluated in step 7 of tick 0, firing closes,
/// and the segment ends after that tick if no lobs remain in flight. No
/// contender means no bonus; a single contender with zero hostile credit
/// receives a recorded zero bonus." Astra: "Preserve the existing
/// tick-limit precedence for a one-tick fixture."
///
/// Catches: a pre-tick termination (tick 0 would not be played), a missing
/// zero bonus for the lone contender (`None` instead of `Some((2, 0))`), a
/// bonus paid with nobody in contention, and `FiringClosed` overriding
/// `TickLimit` on a one-tick segment.
#[test]
fn diagnostic_zero_and_one_contender_starts() {
    for (two, contenders, bonus) in [
        (minimum_unit(), vec![], None),
        (minimum_armed(), vec![2], Some((2, Credit::zero()))),
    ] {
        for (ticks, reason) in [(6000, EndReason::FiringClosed), (1, EndReason::TickLimit)] {
            let mut rules = duel_rules();
            rules.params.segment_ticks = ticks;
            let mut s = diagnostic(rules, vec![(2, minimum_unit())], vec![(1, two.clone())]);
            assert!(s.is_diagnostic() && !s.scored());
            assert_eq!(s.contenders(), contenders, "before tick 0 is played");
            s.step();
            assert!(s.finished(), "{ticks}");
            assert_eq!(s.tick(), 1);
            let ending = s.ending().unwrap();
            assert_eq!(ending.reason, reason, "{ticks}");
            assert_eq!(ending.last_tick, 0);
            assert_eq!(ending.contenders, contenders);
            assert_eq!(ending.bonus, bonus);
            assert_eq!(s.firing_closed(), Some(0));
            let m = s.metrics();
            assert_eq!(m.teams[&1].eliminated_on, Some(0));
            assert_eq!(m.first_elimination, Some(0));
            // "An elimination on tick zero has zero preceding credit", for
            // both teams (an empty map would also pass `all`).
            assert_eq!(
                m.credit_at_first_elimination
                    .keys()
                    .copied()
                    .collect::<Vec<_>>(),
                vec![1, 2]
            );
            assert!(m
                .credit_at_first_elimination
                .values()
                .all(|(before, on)| before.is_zero() && on.is_zero()));
            // Ruleset v12 §9.5 [council]: gate 1's two waiting-or-deployed
            // Minimum units at full price, and no friendly involvement for
            // an entry that began without an armed unit.
            let e = &m.eliminations[&1];
            assert_eq!((e.tick, e.unarmed.units, e.friendly), (0, 2, false));
            assert_eq!(e.unarmed.value, Credit::from_integer(76.into()));
            assert_eq!(m.eliminations.contains_key(&2), contenders.is_empty());
            assert_eq!(m.unarmed_at_end[&1].units, 2);
            assert_eq!(m.unarmed_at_end[&1].value, Credit::from_integer(76.into()));
            let gate2 = if contenders.is_empty() {
                (1, 38)
            } else {
                (0, 0)
            };
            assert_eq!(
                (
                    m.unarmed_at_end[&2].units,
                    m.unarmed_at_end[&2].value.clone()
                ),
                (gate2.0, Credit::from_integer(gate2.1.into()))
            );
            assert!(!s.scored(), "a diagnostic run is never official");
        }
    }
}

/// Ruleset v12 §3.1 [agreed]: "A competitive skirmish entry must contain at
/// least one armed unit [...]. The condition is enforced when an entry is
/// admitted to a competitive segment, not when a roster is built."
///
/// - A roster without an armed unit builds.
/// - Competitive admission refuses every unarmed entry, naming their gates
///   in gate order, however the entries are listed.
/// - The diagnostic path admits them and keeps the field and roster checks.
/// - A diagnostic run is never official, even with armed rosters, and is
///   distinguished in the state hash.
///
/// Catches: enforcement at roster build, a refusal that names whichever
/// entry came first, a diagnostic path that skips the other checks, and a
/// diagnostic run that could pass for an official one.
#[test]
fn competitive_admission_needs_an_armed_unit_and_diagnostic_runs_are_never_official() {
    let rules = duel_rules();
    let scouts = Roster::from_groups("scouts", vec![(3, UnitChoice::Scout)]);
    assert!(rules.build_roster(&scouts).is_ok(), "the roster builds");
    let entries = |order: [u32; 3]| -> Vec<TeamEntry> {
        let log = Calls::default();
        order
            .iter()
            .map(|&g| match g {
                1 => side(1, vec![(1, minimum_armed())], holds, &log),
                2 => side(2, vec![(3, UnitChoice::Scout)], holds, &log),
                _ => side(3, vec![(2, minimum_unit())], holds, &log),
            })
            .collect()
    };
    for order in [[1, 2, 3], [3, 2, 1], [2, 3, 1]] {
        let refused = Segment::new_unvalidated(rules.clone(), arena(), entries(order), 4).err();
        assert_eq!(refused, Some(SetupError::NoArmedUnit { gates: vec![2, 3] }));
        let s = Segment::diagnostic_unvalidated(rules.clone(), arena(), entries(order), 4).unwrap();
        assert!(s.is_diagnostic() && !s.scored());
    }
    // The public paths check the field first: the test arena is not a
    // valid field, for either path.
    assert!(matches!(
        Segment::diagnostic(rules.clone(), arena(), entries([1, 2, 3]), 4).err(),
        Some(SetupError::Field(_))
    ));
    // A diagnostic entry still has to be a legal roster (here, 25 units).
    let log = Calls::default();
    let too_many = Segment::diagnostic_unvalidated(
        rules.clone(),
        arena(),
        vec![
            side(1, vec![(25, minimum_unit())], holds, &log),
            side(2, vec![(1, minimum_armed())], holds, &log),
        ],
        4,
    );
    assert!(matches!(
        too_many.err(),
        Some(SetupError::Roster { gate: 1, .. })
    ));
    // Armed rosters: competitive is official, diagnostic is not, and the
    // two are told apart in the hash.
    let armed = || {
        let log = Calls::default();
        vec![
            side(1, vec![(1, minimum_armed())], holds, &log),
            side(2, vec![(1, minimum_armed())], holds, &log),
        ]
    };
    let competitive = Segment::new_unvalidated(rules.clone(), arena(), armed(), 4).unwrap();
    let diagnostic = Segment::diagnostic_unvalidated(rules, arena(), armed(), 4).unwrap();
    assert!(competitive.scored() && !competitive.is_diagnostic());
    assert!(!diagnostic.scored() && diagnostic.is_diagnostic());
    assert_ne!(competitive.state_hash(), diagnostic.state_hash());
}

/// The contender list reads each team's own roster positions, whatever
/// order the engine holds its units in: reordering the units before every
/// tick changes nothing in a segment where one team is eliminated with an
/// active scout left.
///
/// Catches: a `contenders()` that stops at the first unit it finds for a
/// team (an armed unit listed after a disabled one would be missed).
#[test]
fn contention_does_not_depend_on_unit_order() {
    let run = |key: Option<u64>| {
        let log = Calls::default();
        let mut s = Segment::new_unvalidated(
            duel_rules(),
            arena(),
            vec![
                side(
                    1,
                    vec![
                        (1, UnitChoice::Scout),
                        (1, minimum_armed()),
                        (1, minimum_armed()),
                    ],
                    holds,
                    &log,
                ),
                side(2, vec![(1, minimum_armed())], holds, &log),
            ],
            4,
        )
        .unwrap();
        s.script_hits([
            hit(5, 1, 1, 99),
            hit(65, 1, 1, 1),
            hit(70, 1, 2, 99),
            hit(130, 1, 2, 1),
        ]);
        let mut seen = Vec::new();
        while !s.finished() {
            if let Some(k) = key {
                s.permute_units(k ^ u64::from(s.tick()));
            }
            s.step();
            seen.push(s.contenders());
        }
        (seen, s.ending().cloned(), s.state_hash())
    };
    let base = run(None);
    assert_eq!(base.0[129], vec![1, 2], "one armed unit stunned is enough");
    assert_eq!(base.0[130], vec![2]);
    assert_eq!(base.1.as_ref().unwrap().last_tick, 130);
    for key in [1, 0x5c0e, 77] {
        assert_eq!(run(Some(key)), base, "{key}");
    }
}

// ------------------------------------------- checkpoint 2 (D1, D2, D5) ----

/// Stands still and never fires, or, for the roster positions in `movers`,
/// drives straight ahead at full speed from tick `from`.
struct Mover {
    moving: bool,
    from: u32,
}
impl Controller for Mover {
    fn command(&mut self, view: &View, _: &mut dyn Draws) -> MoveCommand {
        MoveCommand {
            target_speed: if self.moving && view.tick >= self.from {
                100.0
            } else {
                0.0
            },
            turn: 0.0,
        }
    }
}
struct Movers {
    movers: Vec<usize>,
    from: u32,
}
impl TeamProgram for Movers {
    fn name(&self) -> &str {
        "movers"
    }
    fn version(&self) -> &str {
        "0"
    }
    fn controller(&self, setup: &UnitSetup) -> Box<dyn Controller> {
        Box::new(Mover {
            moving: self.movers.contains(&setup.roster_index),
            from: self.from,
        })
    }
}

fn movers(gate: u32, groups: Vec<(usize, UnitChoice)>, movers: Vec<usize>, from: u32) -> TeamEntry {
    TeamEntry {
        entrant: 100 + u64::from(gate),
        gate,
        roster: Roster::from_groups(format!("gate {gate}"), groups),
        program: Box::new(Movers { movers, from }),
    }
}

/// Lobs from `firer` landing together on `lands_on` at `at`, enough to
/// remove `ip`, each with its own launch tick from `first` (so no two
/// share an event identity) and alternating emitters.
fn pound(s: &mut Segment, lands_on: u32, firer: (u32, usize), at: Vec2, ip: u32, first: u32) {
    let Emitter::Lob(_, l) = spec(s, firer.0, firer.1).emitters[0] else {
        panic!("not a lob emitter");
    };
    for i in 0..ip.div_ceil(l.power) {
        lob_at(
            s,
            lands_on,
            (firer.0, firer.1, (i % 2) as usize),
            first + i,
            at,
        );
    }
}

fn whole_credit(n: i64) -> Credit {
    Credit::from_integer(n.into())
}

/// Astra (regression case 5, D2a): "An eliminated team's unarmed units
/// remain observable, obstruct movement and earn opponents ordinary credit
/// in a continuing three-team segment", with "their remaining value at
/// elimination and at segment end differing correctly". Ruleset v12 §9.6:
/// "Leaving contention does not remove its units [...] Its units remain
/// eligible targets under the ordinary rules."
///
/// Gate 1 (a twin mortar and a Minimum unit) loses its mortar to gate 2 on
/// 65 and is eliminated with its Minimum unit untouched: one unarmed unit
/// worth its full 38. Gates 2 and 3 play on. The Minimum unit is put 15 m
/// ahead of gate 3's Minimum armed, which drives into it from tick 70:
/// gate 3 sees it (proximity sensing) as an active enemy, and its drive
/// stops at contact without pushing it. On 149, the last tick, gate 3's
/// mortar stuns it: gate 3 earns ordinary hostile credit, and the unarmed
/// value left at the end, measured after that final combat, is the value at
/// elimination less exactly what gate 3 earned.
///
/// Catches: an eliminated team's units removed, made invisible, made
/// non-blocking or made untargetable; an award for unarmed units left; a
/// value at end taken before the last combat or one that ignores the
/// stun's payments.
#[test]
fn an_eliminated_teams_unarmed_units_stay_in_play_in_a_continuing_segment() {
    let mut rules = duel_rules();
    rules.params.segment_ticks = 150;
    let mut s = Segment::new_unvalidated(
        rules,
        arena(),
        vec![
            movers(1, vec![(1, twin_mortar()), (1, minimum_unit())], vec![], 0),
            movers(2, vec![(1, twin_mortar())], vec![], 0),
            movers(
                3,
                vec![(1, twin_mortar()), (1, minimum_armed())],
                vec![1],
                70,
            ),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    for (gate, k, x, y) in [
        (1, 0, 150.0, 300.0),
        (1, 1, 150.0, 550.0),
        (2, 0, 850.0, 100.0),
        (3, 0, 850.0, 550.0),
        (3, 1, 600.0, 300.0),
    ] {
        place(&mut s, gate, k, Vec2::new(x, y));
    }
    let mortar = pos(&s, 1, 0);
    let ip = spec(&s, 1, 0).ip;
    pound(&mut s, 5, (2, 0), mortar, ip, 1);
    lob_at(&mut s, 65, (2, 0, 0), 30, mortar);
    run_to(&mut s, 65);
    assert_eq!(s.contenders(), vec![2, 3]);
    assert_eq!(s.firing_closed(), None, "two teams still contend");
    let e = s.metrics().eliminations[&1].clone();
    assert_eq!((e.tick, e.unarmed.units, e.friendly), (65, 1, false));
    assert_eq!(e.unarmed.value, whole_credit(38));

    // Observable and obstructing.
    let ahead = Vec2::new(585.0, 300.0);
    place(&mut s, 1, 1, ahead);
    run_to(&mut s, 95);
    let seen = s
        .picture(3)
        .unwrap()
        .contacts
        .iter()
        .any(|o| o.pos == ahead && o.tick > 65 && matches!(o.state, UnitState::Active { .. }));
    assert!(seen, "gate 3 observes the eliminated team's unit");
    let mover = pos(&s, 3, 1);
    let gap = spec(&s, 3, 1).radius + spec(&s, 1, 1).radius;
    assert!(mover.x < 599.0, "it drove: {mover:?}");
    assert!(
        mover.x - ahead.x >= gap - 1e-9,
        "it stopped at contact: {mover:?}"
    );
    assert_eq!(pos(&s, 1, 1), ahead, "and did not push it");

    // Targetable for ordinary credit.
    let away = Vec2::new(400.0, 500.0);
    place(&mut s, 1, 1, away);
    let before = score(&s, 3).gross();
    assert!(before.is_zero());
    let small = spec(&s, 1, 1).ip;
    pound(&mut s, 149, (3, 0), away, small, 100);
    while !s.finished() {
        s.step();
    }
    let earned = score(&s, 3).gross();
    assert!(earned > whole_credit(0), "gate 3 earned ordinary credit");
    assert!(matches!(
        s.units()
            .into_iter()
            .find(|u| u.gate == 1 && u.roster_index == 1)
            .unwrap()
            .life,
        Life::Stunned { since: 149 }
    ));
    let ending = s.ending().unwrap();
    assert_eq!(
        (
            ending.reason,
            ending.contenders.clone(),
            ending.bonus.clone()
        ),
        (EndReason::TickLimit, vec![2, 3], None)
    );
    let end = &s.metrics().unarmed_at_end;
    assert_eq!(end[&1].units, 1, "a stunned unarmed unit still counts");
    assert_eq!(end[&1].value, &e.unarmed.value - &earned);
    assert_eq!(
        score(&s, 1).raw(),
        -score(&s, 1).friendly.clone() - &score(&s, 1).fouls
    );
    assert_eq!((end[&2].units, end[&3].units), (0, 0));
    assert_record_reproduces_scores(&s);
    assert_units_reconcile(&s);
}

/// Astra (regression case 7, D2b): "The sole armed survivor loses on
/// points", through closure rather than constructed scores. Gate 1 (the
/// survivor) is a twin mortar and two expensive unarmed hulls; gate 2 is
/// one twin mortar. Gate 2 stuns both hulls and itself on 5, and finishes
/// both hulls on 65, earning their whole prices; on 65 gate 1 finishes
/// gate 2's mortar, which its own fire had stunned, so gate 1 earns only
/// the finishing half's quarter of its value. Firing closes on 65 with
/// gate 1 alone in contention: it receives `min(B, 2 × H)`, and still
/// scores less than gate 2. Gate 2's elimination is not friendly: its own
/// hits came on tick 5, not on its elimination tick.
///
/// Catches: a closure that waits for the leader (or for scores), a bonus
/// withheld from a contender that is behind, a friendly-involvement flag
/// that looks at earlier ticks.
#[test]
fn the_sole_armed_survivor_takes_the_bonus_and_still_loses_on_points() {
    use crate::catalogue::{Chassis, ComponentId::*, Mount};
    use crate::unit::{CustomDesign, Part};
    let hull = UnitChoice::Custom(CustomDesign::new(
        "Hull",
        Chassis::L,
        vec![
            Part::new(D3),
            Part::new(P3),
            Part::sensor(S2, Mount::Front),
            Part::new(Plate),
        ],
    ));
    let mut s = Segment::new_unvalidated(
        duel_rules(),
        arena(),
        vec![
            movers(1, vec![(1, twin_mortar()), (2, hull)], vec![], 0),
            movers(2, vec![(1, twin_mortar())], vec![], 0),
        ],
        4,
    )
    .unwrap();
    run_to(&mut s, 0);
    for (gate, k, x, y) in [
        (1, 0, 200.0, 300.0),
        (1, 1, 200.0, 100.0),
        (1, 2, 200.0, 500.0),
        (2, 0, 800.0, 300.0),
    ] {
        place(&mut s, gate, k, Vec2::new(x, y));
    }
    assert!(spec(&s, 1, 1).emitters.is_empty());
    let hull_ip = spec(&s, 1, 1).ip;
    let their_ip = spec(&s, 2, 0).ip;
    let (h1, h2, them) = (pos(&s, 1, 1), pos(&s, 1, 2), pos(&s, 2, 0));
    pound(&mut s, 5, (2, 0), h1, hull_ip, 0);
    pound(&mut s, 5, (2, 0), h2, hull_ip, 20);
    pound(&mut s, 5, (2, 0), them, their_ip, 40);
    lob_at(&mut s, 65, (2, 0, 0), 60, h1);
    lob_at(&mut s, 65, (2, 0, 1), 61, h2);
    lob_at(&mut s, 65, (1, 0, 0), 62, them);
    while !s.finished() {
        s.step();
    }
    let ending = s.ending().unwrap().clone();
    assert_eq!(
        (ending.reason, ending.last_tick, ending.contenders.clone()),
        (EndReason::FiringClosed, 65, vec![1])
    );
    let (g1, g2) = (score(&s, 1), score(&s, 2));
    let v = whole_credit(i64::from(spec(&s, 2, 0).price));
    assert_eq!(
        g1.gross(),
        &v / whole_credit(4),
        "the finishing half's half"
    );
    let bonus = (whole_credit(2) * g1.gross()).min(whole_credit(1000));
    assert!(bonus > whole_credit(0));
    assert_eq!(ending.bonus, Some((1, bonus.clone())));
    assert_eq!(g1.raw(), g1.gross() + &bonus);
    assert!(
        g2.raw() > g1.raw(),
        "the survivor loses on points: {g1:?} {g2:?}"
    );
    let e = &s.metrics().eliminations[&2];
    assert_eq!((e.tick, e.friendly), (65, false));
    assert_record_reproduces_scores(&s);
}

/// Ruleset v12 §9.5 [council] (and the checkpoint 1 review): "Friendly
/// involvement in elimination is true when at least one valid friendly lob
/// hit on the elimination tick struck an armed unit disabled on that tick.
/// Include simultaneous hostile and friendly finishes." Gate 1 has two
/// armed units (twin mortars A and B), both stunned by gate 2 on 5.
///
/// | case | on 65 | on 70 | eliminated | friendly |
/// | --- | --- | --- | --- | --- |
/// | own finish of A only | A by gate 1, B by gate 2 | | 65 | true |
/// | hostile only | A and B by gate 2 | | 65 | false |
/// | both finish A | A by gate 1 and gate 2, B by gate 2 | | 65 | true |
/// | own finish earlier | A by gate 1 | B by gate 2 | 70 | false |
/// | own hit on its unarmed unit | A, B by gate 2; gate 1's lob on its Minimum unit C | | 65 | false |
/// | own finish of its unarmed unit | A, B by gate 2; C (stunned on 5) finished by gate 1 | | 65 | false |
///
/// Each case is played with the teams listed both ways, with the same
/// record. (The rule's "Beam fouls and invalid hits do not count" cannot
/// change the outcome: a beam foul is not a hit, and the only invalid hits
/// are on stunned units inside grace, which cannot be disabled on that
/// tick, so the predicate's validity test is kept for the record only.)
///
/// Catches: membership tested only on the last unit processed (the first
/// case fails if B is checked alone), friendly involvement from a hit on an
/// earlier tick or on a unit not disabled on the tick, from an own hit on
/// an unarmed unit, or from no own hit at all.
#[test]
fn friendly_involvement_is_any_armed_unit_finished_by_its_own_team_on_the_tick() {
    // (name, elimination tick, friendly, unarmed units left at elimination)
    type Case = (&'static str, u32, bool, u64);
    let cases: [Case; 6] = [
        ("own finish of A only", 65, true, 1),
        ("hostile only", 65, false, 1),
        ("both finish A", 65, true, 1),
        ("own finish earlier", 70, false, 1),
        ("own hit on its unarmed unit", 65, false, 1),
        ("own finish of its unarmed unit", 65, false, 0),
    ];
    for (name, tick, friendly, left) in cases {
        let mut records = Vec::new();
        for reversed in [false, true] {
            let mut entries = vec![
                movers(1, vec![(2, twin_mortar()), (1, minimum_unit())], vec![], 0),
                movers(2, vec![(1, twin_mortar())], vec![], 0),
            ];
            if reversed {
                entries.reverse();
            }
            let mut s = Segment::new_unvalidated(duel_rules(), arena(), entries, 4).unwrap();
            run_to(&mut s, 0);
            place(&mut s, 1, 0, Vec2::new(200.0, 150.0));
            place(&mut s, 1, 1, Vec2::new(200.0, 450.0));
            place(&mut s, 1, 2, Vec2::new(500.0, 550.0));
            place(&mut s, 2, 0, Vec2::new(800.0, 300.0));
            let (a, b, c) = (pos(&s, 1, 0), pos(&s, 1, 1), pos(&s, 1, 2));
            let ip = spec(&s, 1, 0).ip;
            pound(&mut s, 5, (2, 0), a, ip, 0);
            pound(&mut s, 5, (2, 0), b, ip, 20);
            match name {
                "own finish of A only" => {
                    lob_at(&mut s, 65, (1, 1, 0), 40, a);
                    lob_at(&mut s, 65, (2, 0, 0), 41, b);
                }
                "hostile only" => {
                    lob_at(&mut s, 65, (2, 0, 0), 40, a);
                    lob_at(&mut s, 65, (2, 0, 1), 41, b);
                }
                "both finish A" => {
                    lob_at(&mut s, 65, (1, 1, 0), 40, a);
                    lob_at(&mut s, 65, (2, 0, 0), 41, a);
                    lob_at(&mut s, 65, (2, 0, 1), 42, b);
                }
                "own finish earlier" => {
                    lob_at(&mut s, 65, (1, 1, 0), 40, a);
                    lob_at(&mut s, 70, (2, 0, 0), 41, b);
                }
                "own hit on its unarmed unit" => {
                    lob_at(&mut s, 65, (1, 0, 0), 40, c);
                    lob_at(&mut s, 65, (2, 0, 0), 41, a);
                    lob_at(&mut s, 65, (2, 0, 1), 42, b);
                }
                _ => {
                    // C is stunned on 5 too, so gate 1's lob on 65 disables
                    // it on the tick hostile fire disables A and B: an own
                    // finish on the elimination tick, of an unarmed unit.
                    let small = spec(&s, 1, 2).ip;
                    pound(&mut s, 5, (2, 0), c, small, 60);
                    lob_at(&mut s, 65, (1, 0, 0), 40, c);
                    lob_at(&mut s, 65, (2, 0, 0), 41, a);
                    lob_at(&mut s, 65, (2, 0, 1), 42, b);
                }
            }
            while !s.finished() {
                s.step();
            }
            let e = s.metrics().eliminations[&1].clone();
            assert_eq!((e.tick, e.friendly), (tick, friendly), "{name} {reversed}");
            assert_eq!(
                e.unarmed.units, left,
                "{name}: the Minimum unit, unless disabled"
            );
            if left == 0 {
                assert!(e.unarmed.value.is_zero());
                let c = s
                    .units()
                    .into_iter()
                    .find(|u| u.gate == 1 && u.roster_index == 2);
                assert!(
                    matches!(c.unwrap().life, Life::Disabled { since: 65 }),
                    "{name}"
                );
            }
            records.push((e, s.metrics().clone(), s.state_hash()));
        }
        assert_eq!(records[0], records[1], "{name}");
    }
}

/// D5 of the checkpoint 1 review: Armed wall's one armed unit, at roster
/// position 23, deploys on tick 46 (`23 ×` the 2-tick interval), and a
/// scheduled armed deployment counts even beyond a shortened tick limit.
/// On a one-tick segment Armed wall stays in contention with its Minimum
/// armed still waiting, and no bonus is paid. Played competitively on
/// Crossroads.
///
/// Catches: a waiting armed unit ignored when its deployment falls after
/// the limit (the segment would close with a bonus for gate 2), and a
/// roster order other than the table's.
#[test]
fn armed_wall_contends_on_a_one_tick_segment_with_its_weapon_still_waiting() {
    use super::program_tests::{recording, Log};
    use crate::reference::{armed_wall, balanced};
    let play = |ticks: u32| {
        let log = Log::default();
        let mut rules = Rules::ref9();
        rules.params.segment_ticks = ticks;
        let mut s = Segment::new(
            rules,
            Field::crossroads(),
            vec![
                recording(1, 1, armed_wall(), &log),
                recording(2, 2, balanced(), &log),
            ],
            9,
        )
        .unwrap();
        while !s.finished() {
            s.step();
        }
        s
    };
    let one = play(1);
    assert!(armed(&spec(&one, 1, 23)) && !armed(&spec(&one, 1, 22)));
    assert!(!one
        .units()
        .iter()
        .any(|u| u.gate == 1 && u.roster_index == 23));
    let ending = one.ending().unwrap();
    assert_eq!(
        (
            ending.reason,
            ending.last_tick,
            ending.contenders.clone(),
            ending.bonus.clone()
        ),
        (EndReason::TickLimit, 0, vec![1, 2], None)
    );
    assert_eq!(one.firing_closed(), None);
    assert!(one.metrics().eliminations.is_empty());
    assert_eq!(one.metrics().unarmed_at_end[&1].units, 23);
    // Its deployment tick.
    let longer = play(47);
    let deployed_on = longer
        .units()
        .into_iter()
        .find(|u| u.gate == 1 && u.roster_index == 23)
        .map(|_| ());
    assert!(deployed_on.is_some());
    let shorter = play(46);
    assert!(!shorter
        .units()
        .iter()
        .any(|u| u.gate == 1 && u.roster_index == 23));
}

/// Ruleset v12 §10.3 [agreed]: "Neither a team's elimination nor the number
/// of teams remaining in contention is supplied as a new controller or
/// coach observation." D1 of the checkpoint 1 review: three teams on
/// Crossroads, all diagnostic. Gate 1 is Armed wall in one run, and in the
/// other the same roster with a Minimum unit at position 23, so gate 1 is
/// in contention throughout one run and eliminated on tick 0 in the other;
/// firing stays open in both. Until position 23 deploys on tick 46, nothing
/// observable differs, so every input gates 2 and 3 receive through tick
/// 45 (the `Debug` of every construction, view and coach view, and each
/// draw), including their coach calls on ticks 0, 20 and 40, must be the
/// same in both runs.
///
/// Catches: any new field, ordering or other channel through which a
/// program could learn of an elimination or the contender count.
#[test]
fn no_program_observes_an_elimination_or_the_contender_count() {
    use super::program_tests::{recording, Log};
    use crate::reference::{armed_wall, balanced, swarm};
    let run = |last: UnitChoice| {
        let mut wall = armed_wall();
        wall.units[23] = last;
        let (two, three, one) = (Log::default(), Log::default(), Log::default());
        let mut s = Segment::diagnostic(
            Rules::ref9(),
            Field::crossroads(),
            vec![
                recording(1, 1, wall, &one),
                recording(2, 2, balanced(), &two),
                recording(3, 3, swarm(), &three),
            ],
            5,
        )
        .unwrap();
        for _ in 0..=45 {
            s.step();
        }
        assert_eq!(s.firing_closed(), None);
        // Gate 1's own coach is still called on every coach tick, eliminated
        // or not: skipping only the eliminated team's coach is an
        // observation too (its own inputs would change).
        for t in [0, 20, 40] {
            assert!(
                one.borrow()
                    .iter()
                    .any(|l| l.starts_with(&format!("coach CoachView {{ tick: {t},"))),
                "gate 1's coach call on {t}"
            );
        }
        let out = (
            two.borrow().clone(),
            three.borrow().clone(),
            s.metrics().teams[&1].eliminated_on,
            s.contenders(),
        );
        out
    };
    let armed_run = run(minimum_armed());
    let unarmed_run = run(minimum_unit());
    assert_eq!((armed_run.2, armed_run.3.clone()), (None, vec![1, 2, 3]));
    assert_eq!(
        (unarmed_run.2, unarmed_run.3.clone()),
        (Some(0), vec![2, 3])
    );
    for log in [&armed_run.0, &armed_run.1] {
        for t in [0, 20, 40] {
            assert!(
                log.iter()
                    .any(|l| l.starts_with(&format!("coach CoachView {{ tick: {t},"))),
                "a coach call on {t}"
            );
        }
        assert!(log.iter().any(|l| l.starts_with("view ")));
    }
    assert_eq!(armed_run.0, unarmed_run.0, "gate 2's inputs");
    assert_eq!(armed_run.1, unarmed_run.1, "gate 3's inputs");
}

/// The state hash covers both §9.5 maps, field by field (E3 of the
/// checkpoint 2 review): changing any one of an elimination's tick, unarmed
/// count, exact unarmed value or friendly flag, or a team's unarmed count
/// or value at end, changes the hash, and restoring it restores the hash.
/// The value changes by a half, so a hash of a rounded value would miss it.
///
/// Catches: either map, or any field of it, left out of the hash, and a
/// value hashed as a float or an integer.
#[test]
fn the_state_hash_covers_every_elimination_statistic() {
    let mut s = diagnostic(
        duel_rules(),
        vec![(2, minimum_unit())],
        vec![(1, minimum_armed())],
    );
    play_out(&mut s);
    let h = s.state_hash();
    let half = Credit::new(1.into(), 2.into());
    type Change = fn(&mut Metrics, &Credit);
    let changes: [(&str, Change); 6] = [
        ("tick", |m, _| m.eliminations.get_mut(&1).unwrap().tick += 1),
        ("units", |m, _| {
            m.eliminations.get_mut(&1).unwrap().unarmed.units += 1
        }),
        ("value", |m, d| {
            let e = m.eliminations.get_mut(&1).unwrap();
            e.unarmed.value = &e.unarmed.value + d;
        }),
        ("friendly", |m, _| {
            let e = m.eliminations.get_mut(&1).unwrap();
            e.friendly = !e.friendly;
        }),
        ("units at end", |m, _| {
            m.unarmed_at_end.get_mut(&1).unwrap().units += 1
        }),
        ("value at end", |m, d| {
            let u = m.unarmed_at_end.get_mut(&1).unwrap();
            u.value = &u.value + d;
        }),
    ];
    for (what, change) in changes {
        let saved = s.metrics.clone();
        change(&mut s.metrics, &half);
        assert_ne!(s.state_hash(), h, "{what}");
        s.metrics = saved;
        assert_eq!(s.state_hash(), h, "{what} restored");
    }
}
