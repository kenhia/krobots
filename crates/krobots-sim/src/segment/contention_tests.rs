//! Armed contention (ruleset v12 §3.1, §9.6 [agreed]; ref-11 §2.1, §9.5;
//! korg work item 5600) and the regression cases of Astra's review
//! (`sprints/planning/scout-controller/reviews/ken-notes-1-astra.md`,
//! "Regression tests for B"). Each test names the wrong implementation it
//! would catch.

use super::combat_tests::run_to;
use super::scoring_tests::{arena, holds, side, Calls};
use super::tests::{duel_rules, hit, no_protection};
use super::*;
use crate::reference::{minimum_armed, minimum_unit};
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
/// Catches: a classification by intent, readiness or shots fired (both
/// teams would leave on tick 0 and firing would close).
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
    play_out(&mut s);
    assert!(s.lobs().is_empty() && s.shots().is_empty(), "nobody fired");
    let ending = s.ending().unwrap();
    assert_eq!(
        (ending.reason, ending.last_tick, ending.contenders.clone()),
        (EndReason::TickLimit, 29, vec![1, 2])
    );
    assert_eq!(ending.bonus, None);
    assert_eq!(s.firing_closed(), None);
    assert_eq!(s.metrics().first_elimination, None);
    assert!(s.scores().iter().all(|x| x.raw().is_zero()));
    assert!(s.scored(), "a competitive segment");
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
            // "An elimination on tick zero has zero preceding credit."
            assert!(m
                .credit_at_first_elimination
                .values()
                .all(|(before, on)| before.is_zero() && on.is_zero()));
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
