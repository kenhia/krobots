//! The sprint 001 replay and fairness tests (WI 5525): two teams that only
//! drive and look play a whole 6000-tick segment on Crossroads, and
//!
//! - the same seed and build give the same final state;
//! - listing the teams the other way round, reordering the engine's units
//!   before every tick, and reversing the field's gate and obstacle arrays
//!   give the same final state.
//!
//! Sprint 002 adds the same for a segment with scripted hits (WI 5549), and
//! for a pairing with lob units (WI 5551).
//!
//! "The same final state" is compared three ways: the state hash, every
//! unit and team summary, and each team's whole controller-visible picture
//! and every controller's state (N8).

use krobots_run::records::records;
use krobots_run::{check_ticks, play, report, setup, survivor_standing, Match, Shuffle};
use krobots_sim::life::Life;
use krobots_sim::random::Role;
use krobots_sim::reference;
use krobots_sim::scoring::{whole, TeamScore};
use krobots_sim::segment::EndReason;
use krobots_sim::segment::Segment;
use krobots_sim::unit::Rules;
use krobots_teams::Program;

fn the_match(seed: u64) -> Match {
    Match {
        seed,
        teams: vec![
            (1, 1, reference::balanced()),
            (2, 2, reference::scout_net()),
        ],
        hits: Vec::new(),
        hold_fire: false,
        programs: Vec::new(),
        ticks: None,
        diagnostic: false,
    }
}

fn assert_same(a: &Segment, b: &Segment, what: &str) {
    assert_eq!(a.units(), b.units(), "{what}: units");
    assert_eq!(a.teams(), b.teams(), "{what}: teams");
    assert_eq!(a.events(), b.events(), "{what}: life events");
    assert_eq!(a.shots(), b.shots(), "{what}: shots");
    assert_eq!(a.lobs(), b.lobs(), "{what}: lobs");
    assert_eq!(a.in_flight(), b.in_flight(), "{what}: lobs in flight");
    assert_eq!(a.hits(), b.hits(), "{what}: hits");
    for gate in [1, 2] {
        assert_eq!(a.picture(gate), b.picture(gate), "{what}: picture {gate}");
    }
    assert_eq!(
        a.controller_states(),
        b.controller_states(),
        "{what}: controllers"
    );
    // The coaches, their orders and every team draw (sprint 006).
    assert_eq!(a.coach_states(), b.coach_states(), "{what}: coaches");
    assert_eq!(a.order_records(), b.order_records(), "{what}: orders");
    for gate in [1, 2] {
        assert_eq!(
            a.standing_orders(gate),
            b.standing_orders(gate),
            "{what}: standing orders {gate}"
        );
    }
    assert_eq!(a.draws(), b.draws(), "{what}: draws");
    assert_eq!(a.failure(), b.failure(), "{what}: failure");
    assert_eq!(a.scores(), b.scores(), "{what}: scores");
    assert_eq!(a.ending(), b.ending(), "{what}: ending");
    assert_eq!(a.firing_closed(), b.firing_closed(), "{what}: closure");
    assert_eq!(a.metrics(), b.metrics(), "{what}: metrics");
    assert_eq!(
        a.scoring_record(),
        b.scoring_record(),
        "{what}: scoring record"
    );
    assert_eq!(a.tick_limit(), b.tick_limit(), "{what}: tick limit");
    for gate in [1, 2] {
        assert_eq!(
            a.pending_observations(gate),
            b.pending_observations(gate),
            "{what}: pending {gate}"
        );
    }
    assert_eq!(a.state_hash(), b.state_hash(), "{what}: hash");
}

/// Checkpoint 2 review F1 and F2 on a played segment: the scoring record's
/// signed totals reproduce every `H`, `F` and `Q`, no value goes unpaid in a
/// competitive segment (Astra's invariant), and each team's unit lines add
/// up to its counts.
fn assert_records_reconcile(s: &Segment) {
    let record = s.scoring_record();
    for sc in s.scores() {
        assert_eq!(
            record.totals(sc.gate),
            (sc.gross(), sc.friendly.clone(), sc.fouls.clone()),
            "gate {}",
            sc.gate
        );
    }
    assert_eq!(record.unpaid, whole(0), "a nonzero award met a zero weight");
    let m = s.metrics();
    for t in s.teams() {
        let lines: Vec<_> = (0..t.roster_units)
            .map(|k| &m.units[&(t.gate, k)])
            .collect();
        let team = &m.teams[&t.gate];
        assert_eq!(lines.iter().map(|u| u.requests).sum::<u64>(), team.requests);
        assert_eq!(
            lines
                .iter()
                .map(|u| u.refusals.values().sum::<u64>())
                .sum::<u64>(),
            team.refusals.values().sum::<u64>()
        );
        assert_eq!(
            lines.iter().map(|u| u.beams.foul).sum::<u64>(),
            team.beams.foul
        );
        assert_eq!(
            lines.iter().map(|u| u.beams.valid).sum::<u64>(),
            team.beams.valid
        );
        assert_eq!(
            lines.iter().map(|u| u.lobs_launched).sum::<u64>(),
            team.lobs_launched
        );
        assert_eq!(
            lines.iter().map(|u| u.hits_received).sum::<u64>(),
            team.hits_received
        );
        let ip = lines.iter().fold(whole(0), |a, u| a + &u.ip_removed);
        assert_eq!(ip, team.ip_removed);
    }
    assert_eq!(
        record.fouls.len() as u64,
        m.teams.values().map(|t| t.beams.foul).sum::<u64>()
    );
}

#[test]
fn a_whole_segment_replays_identically_and_ignores_every_order() {
    let m = the_match(20261219);
    let first = play(&m, Shuffle::default()).unwrap();

    // The segment was played out and something happened in it.
    assert_eq!(first.tick(), 6000);
    for t in &first.teams() {
        assert_eq!(t.deployed, t.roster_units, "{t:?}");
        assert!(t.blocks > 0 && t.contacts > 0, "{t:?}");
    }
    assert!(first
        .units()
        .iter()
        .all(|u| !u.protected && u.energy.is_finite()));
    // Both teams fire beams (WI 5550), and they land.
    for gate in [1, 2] {
        assert!(first.shots().iter().any(|x| x.gate == gate), "gate {gate}");
        assert!(first.hits().iter().any(|h| h.firer_gate == gate && h.valid));
    }
    assert!(!first.events().is_empty());
    // Firing gives shooters away and hits are reported (WI 5552).
    for t in &first.teams() {
        assert!(t.reveals > 0 && t.hit_reports > 0, "{t:?}");
    }

    let again = play(&m, Shuffle::default()).unwrap();
    assert_same(&first, &again, "again");
    let shuffled = Shuffle {
        reverse_teams: true,
        unit_key: Some(0x5eed),
        ..Shuffle::default()
    };
    assert_same(&first, &play(&m, shuffled).unwrap(), "shuffled");
    let gates = Shuffle {
        reverse_gates: true,
        ..Shuffle::default()
    };
    assert_same(&first, &play(&m, gates).unwrap(), "gate array reversed");
    let obstacles = Shuffle {
        reverse_obstacles: true,
        ..Shuffle::default()
    };
    assert_same(
        &first,
        &play(&m, obstacles).unwrap(),
        "obstacle array reversed",
    );
}

/// WI 5549: "a segment in which units are stunned, reboot and are disabled
/// by scripted hits replays identically under every shuffle." The demo
/// script on a whole Crossroads segment, compared as above under every
/// shuffle the runner has, and the script given in reverse order.
#[test]
fn a_segment_with_the_life_cycle_replays_identically_and_ignores_every_order() {
    use krobots_sim::life::{Change, Life};
    let m = Match {
        hits: krobots_run::demo_hits(),
        hold_fire: true,
        programs: Vec::new(),
        ticks: None,
        ..the_match(20261219)
    };
    let first = play(&m, Shuffle::default()).unwrap();
    let changes: Vec<(u32, u32, usize, Change)> = first
        .events()
        .iter()
        .map(|e| (e.tick, e.gate, e.roster_index, e.change))
        .collect();
    assert_eq!(
        changes,
        vec![
            (200, 1, 10, Change::Stunned),
            (260, 1, 10, Change::Disabled { from_active: false }),
            (300, 2, 12, Change::Stunned),
            (450, 2, 12, Change::Rebooted),
            (500, 2, 12, Change::Disabled { from_active: true }),
            (1000, 1, 5, Change::Stunned),
            (1000, 2, 0, Change::Stunned),
            (1150, 1, 5, Change::Rebooted),
            (1150, 2, 0, Change::Rebooted),
            (1200, 1, 5, Change::Disabled { from_active: true }),
        ]
    );
    let units = first.units();
    let at = |g: u32, k: usize| {
        units
            .iter()
            .find(|u| u.gate == g && u.roster_index == k)
            .unwrap()
    };
    assert_eq!(at(1, 4).ip, 5);
    assert_eq!(at(2, 0).life, Life::Active);
    assert_eq!(at(1, 10).life, Life::Disabled { since: 260 });
    // The disabled Heavy never moved after it was stunned.
    assert_eq!(at(1, 10).speed, 0.0);
    assert_ne!(
        first.state_hash(),
        play(&the_match(20261219), Shuffle::default())
            .unwrap()
            .state_hash()
    );

    assert_same(&first, &play(&m, Shuffle::default()).unwrap(), "again");
    for (what, shuffle) in [
        (
            "shuffled",
            Shuffle {
                reverse_teams: true,
                unit_key: Some(0x5eed),
                ..Shuffle::default()
            },
        ),
        (
            "gate array reversed",
            Shuffle {
                reverse_gates: true,
                ..Shuffle::default()
            },
        ),
        (
            "obstacle array reversed",
            Shuffle {
                reverse_obstacles: true,
                ..Shuffle::default()
            },
        ),
    ] {
        assert_same(&first, &play(&m, shuffle).unwrap(), what);
    }
    let mut reversed = m.clone();
    reversed.hits.reverse();
    assert_same(
        &first,
        &play(&reversed, Shuffle::default()).unwrap(),
        "script reversed",
    );
}

#[test]
fn a_different_seed_or_gate_exchange_changes_the_segment_seed() {
    let a = krobots_run::setup(&the_match(1), Shuffle::default()).unwrap();
    let b = krobots_run::setup(&the_match(2), Shuffle::default()).unwrap();
    assert_ne!(a.seed(), b.seed());
    // N11, P3: two copies of the same named roster, distinct entrants,
    // gates exchanged. Only the entrant identities tell the two apart.
    let twins = |g1: u32, g2: u32| Match {
        seed: 1,
        teams: vec![
            (10, g1, reference::balanced()),
            (20, g2, reference::balanced()),
        ],
        hits: Vec::new(),
        hold_fire: false,
        programs: Vec::new(),
        ticks: None,
        diagnostic: false,
    };
    let c = krobots_run::setup(&twins(1, 2), Shuffle::default()).unwrap();
    let d = krobots_run::setup(&twins(2, 1), Shuffle::default()).unwrap();
    assert_ne!(c.seed(), d.seed());
}

/// N9: every result is labelled unmetered (ref-7 §6, Ken 2026-12-18), in
/// the record and in the binary's output.
#[test]
fn results_are_labelled_unmetered() {
    let m = the_match(3);
    let s = krobots_run::setup(&m, Shuffle::default()).unwrap();
    let r = report(&m, Shuffle::default(), &s);
    assert!(r.lines().any(|l| l == "compute: unmetered"), "{r}");
    // ref-11 §8.1: the scout controller's version is recorded with every
    // result.
    assert!(r.lines().any(|l| l == "scout controller: scout-2"), "{r}");
    // Ruleset v12 §10.3 [council]: so is the shared maths'.
    assert!(r.lines().any(|l| l == "maths: krobots-maths-1"), "{r}");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_krobots-run"))
        .args(["--seed", "3"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.lines().any(|l| l == "compute: unmetered"), "{text}");
}

/// A6 (korg:5558): the scripted demonstration names roster positions of
/// Balanced at gate 1 and Scout net at gate 2, so `--scripted-hits` with
/// any other pairing is refused with an explanation, not played as a
/// misleading demonstration. The default pairing still plays it.
#[test]
fn the_scripted_demonstration_refuses_other_rosters() {
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_krobots-run"))
            .args(args)
            .output()
            .unwrap()
    };
    for args in [
        &[
            "--scripted-hits",
            "--gate1",
            "Beam batteries",
            "--gate2",
            "Beam batteries",
        ][..],
        &["--scripted-hits", "--gate2", "Balanced"][..],
        &["--gate1", "Scout net", "--scripted-hits"][..],
    ] {
        let out = run(args);
        assert!(!out.status.success(), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("--scripted-hits")
                && err.contains("Balanced")
                && err.contains("Scout net"),
            "{args:?}: {err}"
        );
        assert!(out.stdout.is_empty(), "{args:?}: nothing played");
    }
    let out = run(&["--seed", "3", "--scripted-hits", "--gate1", "Balanced"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("scripted hits: 9"), "{text}");
    // Without the demonstration any pairing plays.
    assert!(run(&["--seed", "3", "--gate1", "Beam batteries"])
        .status
        .success());
}

/// B2 (korg:5560): a controller declares all persistent private state that
/// can affect a future command (N8). Two matches that differ only in
/// whether the test team holds fire, with empty scripts in both, differ in
/// controller state and hash once the first team-controlled units have
/// deployed, before any unit can legally fire (every unit is protected on
/// deployment). Since sprint 007 an XS spec scout runs the fixed
/// controller, which has no firing mode, and Balanced's first four units
/// are scouts, so the segment plays until its fifth unit, the Trooper, has
/// deployed.
#[test]
fn the_firing_mode_is_declared_controller_state() {
    let run = |hold_fire: bool| {
        let m = Match {
            hold_fire,
            ..the_match(3)
        };
        let mut s = krobots_run::setup(&m, Shuffle::default()).unwrap();
        let trooper = Rules::ref9().params.deployment_tick(4);
        while s.tick() <= trooper {
            s.step();
        }
        assert!(s.shots().is_empty());
        (s.controller_states(), s.state_hash())
    };
    let (a, b) = (run(false), run(true));
    assert_ne!(a.0, b.0, "controller states");
    assert_ne!(a.1, b.1, "hash");
}

/// WI 5551: "a segment with lobs in flight replays identically under every
/// shuffle". Mortar battery against Full mixed: lobs are launched, land and
/// hit, and every reordering gives the same segment.
#[test]
fn a_segment_with_lobs_replays_identically_and_ignores_every_order() {
    use krobots_sim::segment::Weapon;
    let m = Match {
        teams: vec![
            (1, 1, reference::mortar_battery()),
            (2, 2, reference::full_mixed()),
        ],
        ..the_match(20261219)
    };
    let first = play(&m, Shuffle::default()).unwrap();
    assert!(first.lobs().iter().any(|l| l.gate == 1));
    assert!(first
        .hits()
        .iter()
        .any(|h| h.weapon == Weapon::Lob && h.valid));
    for shuffle in [
        Shuffle {
            reverse_teams: true,
            unit_key: Some(0x10b5),
            ..Shuffle::default()
        },
        Shuffle {
            reverse_gates: true,
            reverse_obstacles: true,
            unit_key: Some(7),
            ..Shuffle::default()
        },
    ] {
        assert_same(&first, &play(&m, shuffle).unwrap(), &format!("{shuffle:?}"));
    }
}

/// WI 5553: "Done when two test teams play a full Crossroads segment with
/// shooting, the result prints a score, and the same seed and build give
/// the same result and hash under every shuffle (teams, units, gate array,
/// obstacle array)." S20: "A full segment means a segment played to its
/// lawful end. Require a separate tick-limit fixture." Wanderer (Balanced)
/// against Hunter (Scout net): seed 109 ends early, after the last of one
/// team's armed units is disabled (ruleset v12 §9.6); seed 12 plays to the
/// tick limit. Both are scored, both teams earn hostile credit, and every
/// reordering gives the same scores, ending, metrics and hash.
#[test]
fn scored_segments_between_the_fighting_teams_ignore_every_order() {
    for (seed, reason) in [
        // Seed 7 ended early until sprint 007 gave scouts the fixed
        // controller, and seed 11 until sprint 008's armed contention ended
        // it after tick 4015 instead of 4156. Seed 12 was this fixture until
        // sprint 009 (`scout-2`: keep-away ignores enemy scouts), after
        // which no lobs were in flight when its loser was eliminated. Of
        // seeds 1 to 160, the segments that end with lobs still in flight
        // after the elimination are 63, 88, 108, 109, 110, 116, 119 and 140. In
        // seed 109, Scout net loses its last weapon on tick 3725 with five
        // scouts still in play, and the segment ends after 3755, once the
        // lobs in flight have landed: a team reduced to scouts ends the
        // segment (the tick-limit test below uses seed 3, which ends after
        // tick 4601). It survived the shared maths of sprint 010 unchanged.
        (109, EndReason::FiringClosed),
        // Seed 20261219 played to the tick limit until sprint 006's exact
        // heading wrap (checkpoint 1, H4) moved a heading by an ulp, and
        // seed 3 until the scouts moved (sprint 007 checkpoint 2); seed 1
        // from then until sprint 010's shared maths, after which it ends
        // after tick 5871. Seed 12 is the tick-limit fixture now.
        (12, EndReason::TickLimit),
    ] {
        let m = Match {
            programs: vec![Program::Wanderer, Program::Hunter],
            ..the_match(seed)
        };
        let first = play(&m, Shuffle::default()).unwrap();
        let ending = first.ending().expect("ended").clone();
        assert_eq!(ending.reason, reason, "seed {seed}");
        assert!(first.scored());
        assert_eq!(first.tick(), ending.last_tick + 1);
        match reason {
            EndReason::FiringClosed => {
                assert!(first.tick() < 6000);
                assert_eq!(ending.contenders.len(), 1);
                assert!(ending.bonus.is_some());
                assert!(first.in_flight().is_empty());
                // Ruleset v12 §9.6: a team reduced to unarmed units (here
                // Scout net, down to scouts) leaves contention, and that
                // ends the segment. Its scouts are still in play, and the
                // §9.5 elimination record counts them and their value.
                let loser = if ending.contenders == [1] { 2 } else { 1 };
                let left: Vec<_> = first
                    .units()
                    .into_iter()
                    .filter(|u| u.gate == loser && !matches!(u.life, Life::Disabled { .. }))
                    .collect();
                assert!(!left.is_empty(), "seed {seed}: units left in play");
                for u in &left {
                    let spec = first.unit_spec(loser, u.roster_index).unwrap();
                    assert!(spec.emitters.is_empty(), "seed {seed}: {u:?}");
                }
                let e = &first.metrics().eliminations[&loser];
                assert_eq!(Some(e.tick), first.firing_closed());
                assert!(e.tick < ending.last_tick, "lobs were in flight");
                assert!(e.unarmed.units >= left.len() as u64);
                // Five of Scout net's scouts, worth 75 together, still in
                // play when its last weapon went.
                assert_eq!(
                    (loser, e.tick, e.unarmed.units, e.unarmed.value.clone()),
                    (2, 3725, 5, whole(75))
                );
                assert!(!first
                    .metrics()
                    .eliminations
                    .contains_key(&ending.contenders[0]));
                let r = report(&m, Shuffle::default(), &first);
                let line = format!("elimination gate {loser}: tick {}", e.tick);
                assert!(r.lines().any(|l| l.starts_with(&line)), "{r}");
            }
            EndReason::TickLimit => {
                assert_eq!(first.tick(), 6000);
                assert_eq!(ending.contenders, vec![1, 2]);
                assert!(ending.bonus.is_none());
            }
        }
        for sc in first.scores() {
            assert!(sc.gross() > whole(0), "seed {seed}: {sc:?}");
        }
        // Hunter is coached (sprint 006; Astra's cp2 review, J7
        // "Fairness": a coached mixed roster that shoots and scores):
        // its coach calls, its orders are accepted, its programs draw, and
        // every reordering below reproduces all of it.
        let hunter = &first.teams()[1];
        assert!(hunter.coached && hunter.coach_calls > 0, "{hunter:?}");
        assert!(hunter.orders_accepted > 0 && hunter.coach_faults.is_empty());
        assert!(
            !first.teams()[0].coached,
            "Wanderer is the no-coach fixture"
        );
        let draws = first.draws();
        assert!(draws
            .iter()
            .any(|d| d.role == Role::Coach && d.entrant == 2));
        assert!(draws.iter().any(|d| matches!(d.role, Role::Controller(_))));
        assert!(draws.iter().all(|d| d.entrant == 2), "Wanderer never draws");
        assert!(first.shots().iter().any(|x| x.gate == 2 && x.tick > 0));
        assert_records_reconcile(&first);
        assert_eq!(first.ending().unwrap().tick_limit, 6000);
        assert!(first.teams().iter().all(|t| t.broadcasts > 0));
        let r = report(&m, Shuffle::default(), &first);
        assert!(r.lines().any(|l| l.starts_with("score gate 1: raw")), "{r}");
        assert!(r.lines().any(|l| l.starts_with("ending: ")), "{r}");
        assert!(r.lines().any(|l| l == "score: official"), "{r}");
        for shuffle in [
            Shuffle {
                reverse_teams: true,
                unit_key: Some(0x5c0e),
                ..Shuffle::default()
            },
            Shuffle {
                reverse_gates: true,
                ..Shuffle::default()
            },
            Shuffle {
                reverse_obstacles: true,
                ..Shuffle::default()
            },
        ] {
            let other = play(&m, shuffle).unwrap();
            assert_same(&first, &other, &format!("{seed} {shuffle:?}"));
            // The result log, elimination and ending records included.
            assert_eq!(records(&first), records(&other), "{seed} {shuffle:?}");
        }
    }
}

/// S12: "Retain the existing life-cycle demonstration, clearly labelled
/// unscored."
#[test]
fn the_scripted_demonstration_is_labelled_unscored() {
    let m = Match {
        hits: krobots_run::demo_hits(),
        hold_fire: true,
        ..the_match(3)
    };
    let s = krobots_run::setup(&m, Shuffle::default()).unwrap();
    assert!(!s.scored());
    let r = report(&m, Shuffle::default(), &s);
    assert!(r.lines().any(|l| l.starts_with("score: unscored")), "{r}");
}

/// F3: ruleset v10 §10.3 [council]: "Record the configured segment tick
/// limit separately from the number of ticks actually played. Record any
/// override of a named configuration needed to reproduce the segment. A
/// segment must have a positive configured tick limit." Seed 3 ends early
/// after tick 4601 whatever the limit (5500 or 6000), but the limit sets
/// the broadcast schedule (with 5500 its last quarter begins on tick 4125,
/// with 6000 on 4500), so it is recorded, compared and hashed. (Seed 19
/// was this fixture until sprint 009, after which it ends after tick 3805,
/// before the two schedules differ; seed 2 until sprint 010's shared maths,
/// after which its ending moves with the limit.) A zero
/// limit is refused by the engine, and `--ticks` allows 1 to 6000.
#[test]
fn the_configured_tick_limit_is_recorded_apart_from_the_ticks_played() {
    let fighting = |ticks| Match {
        programs: vec![Program::Wanderer, Program::Hunter],
        ticks,
        ..the_match(3)
    };
    let full = play(&fighting(None), Shuffle::default()).unwrap();
    let short = play(&fighting(Some(5500)), Shuffle::default()).unwrap();
    assert_eq!((full.tick_limit(), short.tick_limit()), (6000, 5500));
    assert_eq!(full.tick(), short.tick(), "both end after the same tick");
    assert_eq!(short.ending().unwrap().tick_limit, 5500);
    assert_ne!(full.teams()[0].broadcasts, short.teams()[0].broadcasts);
    assert_ne!(full.state_hash(), short.state_hash());
    let r = report(&fighting(Some(5500)), Shuffle::default(), &short);
    assert!(
        r.lines()
            .any(|l| l == "segment tick limit: 5500 (override of ref-12's 6000)"),
        "{r}"
    );
    let r = report(&fighting(None), Shuffle::default(), &full);
    assert!(
        r.lines().any(|l| l == "segment tick limit: 6000 (ref-12)"),
        "{r}"
    );
    assert!(setup(&fighting(Some(0)), Shuffle::default()).is_err());
    assert!(check_ticks(0).is_err() && check_ticks(6001).is_err());
    assert!(check_ticks(1).is_ok() && check_ticks(6000).is_ok());
}

/// Ruleset v10 §9.5 [council]: "For the sole-survivor statistic, record a
/// tie for highest score when no other team has a greater raw score and at
/// least one other team has an equal raw score. A survivor tied with
/// another team below the highest score records a loss."
#[test]
fn a_survivor_tied_below_the_top_score_loses() {
    let team = |gate: u32, h: i64| {
        let mut t = TeamScore::new(gate);
        t.bonus = whole(h);
        t
    };
    let three = |a, b, c| vec![team(1, a), team(2, b), team(3, c)];
    assert_eq!(survivor_standing(&three(10, 10, 20), 1), (true, false));
    assert_eq!(survivor_standing(&three(20, 20, 10), 1), (false, true));
    assert_eq!(survivor_standing(&three(20, 10, 10), 1), (false, false));
    assert_eq!(survivor_standing(&three(5, 10, 20), 1), (true, false));
}
